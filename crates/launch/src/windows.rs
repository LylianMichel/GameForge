use super::{ApprovedTarget, LaunchError, LaunchMethod};
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_CANCELLED, ERROR_ELEVATION_REQUIRED, ERROR_FILE_NOT_FOUND,
    ERROR_NO_ASSOCIATION, ERROR_PATH_NOT_FOUND, ERROR_SHARING_VIOLATION, E_ACCESSDENIED, S_OK,
};
use windows_sys::Win32::Globalization::{CompareStringOrdinal, CSTR_EQUAL};
use windows_sys::Win32::Storage::FileSystem::{
    GetBinaryTypeW, GetDriveTypeW, GetFileInformationByHandle, GetFileType,
    GetFinalPathNameByHandleW, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    FILE_TYPE_DISK, VOLUME_NAME_DOS, VOLUME_NAME_GUID,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;
use windows_sys::Win32::System::WindowsProgramming::{
    DRIVE_FIXED, DRIVE_REMOVABLE, SCS_32BIT_BINARY, SCS_64BIT_BINARY,
};
use windows_sys::Win32::UI::Shell::{
    AssocQueryStringW, ShellExecuteExW, ASSOCF_IS_PROTOCOL, ASSOCF_NOTRUNCATE, ASSOCSTR_EXECUTABLE,
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SE_ERR_ACCESSDENIED, SE_ERR_ASSOCINCOMPLETE, SE_ERR_FNF,
    SE_ERR_NOASSOC, SE_ERR_PNF, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDNO, IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_SETFOREGROUND, MB_YESNO,
    SW_SHOWNORMAL,
};

const PATH_BUFFER_LEN: usize = 32_768;

pub(super) fn dispatch(target: ApprovedTarget) -> Result<LaunchMethod, LaunchError> {
    match target {
        ApprovedTarget::Steam { uri, install_dir } => {
            dispatch_official(&uri, &install_dir, "steam", "steam.exe")?;
            Ok(LaunchMethod::Steam)
        }
        ApprovedTarget::Epic { uri, install_dir } => {
            dispatch_official(
                &uri,
                &install_dir,
                "com.epicgames.launcher",
                "EpicGamesLauncher.exe",
            )?;
            Ok(LaunchMethod::Epic)
        }
        ApprovedTarget::Manual { executable } => {
            launch_manual(&executable, confirm_manual)?;
            Ok(LaunchMethod::Manual)
        }
    }
}

fn launch_manual(
    executable: &Path,
    confirm: impl FnOnce(&Path) -> Result<(), LaunchError>,
) -> Result<Child, LaunchError> {
    let path = hold_local_path(executable, PathKind::Executable)?;
    validate_manual(&path)?;
    confirm(&path.dos)?;
    spawn_manual(&path.dos)
}

fn dispatch_official(
    uri: &str,
    install_dir: &Path,
    scheme: &str,
    client_name: &str,
) -> Result<(), LaunchError> {
    let _installation = hold_local_path(install_dir, PathKind::Directory)?;

    // A dedicated STA also works when the caller belongs to a different COM apartment.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .spawn_scoped(scope, || open_protocol(uri, scheme, client_name))
            .map_err(|_| LaunchError::DispatchFailed)?
            .join()
            .map_err(|_| LaunchError::DispatchFailed)?
    })
}

fn open_protocol(uri: &str, scheme: &str, client_name: &str) -> Result<(), LaunchError> {
    let _com = ShellApartment::initialize()?;
    let verb = wide(OsStr::new("open"))?;
    let handler = associated_executable(scheme, &verb)?;
    let handler = hold_local_path(&handler, PathKind::Executable).map_err(client_error)?;
    let name = handler
        .dos
        .file_name()
        .ok_or(LaunchError::ClientUntrusted)?;
    if !ordinal_eq(name, OsStr::new(client_name)) {
        return Err(LaunchError::ClientUntrusted);
    }
    validate_binary(&handler.dos).map_err(client_error)?;

    // Windows owns the registered protocol command and resolves it at dispatch time.
    // The local path and executable name checks provide no publisher attestation.
    let uri = wide(OsStr::new(uri))?;
    let mut execute = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb.as_ptr(),
        lpFile: uri.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };

    // The UTF-16 strings and the structure remain alive for the synchronous call.
    if unsafe { ShellExecuteExW(&mut execute) } == 0 {
        return Err(shell_error(
            io::Error::last_os_error(),
            execute.hInstApp as usize,
        ));
    }
    Ok(())
}

struct ShellApartment;

impl ShellApartment {
    fn initialize() -> Result<Self, LaunchError> {
        // This runs on the fresh worker and balances every successful initialization.
        if unsafe {
            CoInitializeEx(
                null(),
                (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
            )
        } < 0
        {
            return Err(LaunchError::DispatchFailed);
        }
        Ok(Self)
    }
}

impl Drop for ShellApartment {
    fn drop(&mut self) {
        // ShellApartment is only used on the thread that initialized COM.
        unsafe { CoUninitialize() };
    }
}

fn associated_executable(scheme: &str, verb: &[u16]) -> Result<PathBuf, LaunchError> {
    let scheme = wide(OsStr::new(scheme))?;
    let mut buffer = vec![0; PATH_BUFFER_LEN];
    let mut length = buffer.len() as u32;
    // The input strings are NUL-terminated and the writable buffer has the given capacity.
    let result = unsafe {
        AssocQueryStringW(
            ASSOCF_IS_PROTOCOL | ASSOCF_NOTRUNCATE,
            ASSOCSTR_EXECUTABLE,
            scheme.as_ptr(),
            verb.as_ptr(),
            buffer.as_mut_ptr(),
            &mut length,
        )
    };
    match result {
        S_OK => {
            let end = buffer
                .iter()
                .position(|&unit| unit == 0)
                .filter(|&end| end != 0)
                .ok_or(LaunchError::ClientUnavailable)?;
            Ok(PathBuf::from(OsString::from_wide(&buffer[..end])))
        }
        E_ACCESSDENIED => Err(LaunchError::AccessDenied),
        _ => Err(LaunchError::ClientUnavailable),
    }
}

#[derive(Clone, Copy)]
enum PathKind {
    Directory,
    Executable,
}

struct HeldPath {
    _handles: Vec<File>,
    dos: PathBuf,
    volume: PathBuf,
    link_count: u32,
}

fn hold_local_path(path: &Path, kind: PathKind) -> Result<HeldPath, LaunchError> {
    let mut components = path.components();
    let drive = match components.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(letter) => letter,
            _ => return Err(LaunchError::InvalidTarget),
        },
        _ => return Err(LaunchError::InvalidTarget),
    };
    if components.next() != Some(Component::RootDir) {
        return Err(LaunchError::InvalidTarget);
    }

    let root = format!("{}:\\", char::from(drive));
    let root_wide = wide(OsStr::new(&root))?;
    // The drive name includes the trailing separator required by GetDriveTypeW.
    if !matches!(
        unsafe { GetDriveTypeW(root_wide.as_ptr()) },
        DRIVE_FIXED | DRIVE_REMOVABLE
    ) {
        return Err(LaunchError::InvalidTarget);
    }

    let root_literal = PathBuf::from(format!(r"\\?\{root}"));
    let (root_handle, mut info) = hold_component(&root_literal, PathKind::Directory)?;
    let mut current = final_path(&root_handle, VOLUME_NAME_GUID)?;
    if current.parent().is_some() {
        // A substituted drive can root a path inside another directory.
        return Err(LaunchError::InvalidTarget);
    }
    let mut handles = vec![root_handle];
    let mut components = components.peekable();
    if components.peek().is_none() && matches!(kind, PathKind::Executable) {
        return Err(LaunchError::InvalidTarget);
    }

    while let Some(component) = components.next() {
        let Component::Normal(name) = component else {
            return Err(LaunchError::InvalidTarget);
        };
        if !valid_component(name) {
            return Err(LaunchError::InvalidTarget);
        }
        current.push(name);
        let component_kind = if components.peek().is_some() {
            PathKind::Directory
        } else {
            kind
        };
        let (handle, component_info) = hold_component(&current, component_kind)?;
        handles.push(handle);
        info = component_info;
    }

    let final_handle = handles.last().ok_or(LaunchError::InvalidTarget)?;
    let dos = final_path(final_handle, VOLUME_NAME_DOS)?;
    let volume = final_path(final_handle, VOLUME_NAME_GUID)?;
    Ok(HeldPath {
        _handles: handles,
        dos,
        volume,
        link_count: info.nNumberOfLinks,
    })
}

fn hold_component(
    path: &Path,
    kind: PathKind,
) -> Result<(File, BY_HANDLE_FILE_INFORMATION), LaunchError> {
    // Read-data access participates in sharing checks. Excluding write and delete sharing
    // keeps the opened path components and executable in place while dispatch is pending.
    let handle = OpenOptions::new()
        .access_mode(FILE_READ_DATA | FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(path_error)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // The descriptor remains open and info points to writable storage of the documented size.
    unsafe {
        if GetFileType(handle.as_raw_handle()) != FILE_TYPE_DISK {
            return Err(LaunchError::InvalidTarget);
        }
        if GetFileInformationByHandle(handle.as_raw_handle(), &mut info) == 0 {
            return Err(path_error(io::Error::last_os_error()));
        }
    }
    let directory = info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0;
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || directory != matches!(kind, PathKind::Directory)
    {
        return Err(LaunchError::InvalidTarget);
    }
    Ok((handle, info))
}

fn valid_component(name: &OsStr) -> bool {
    name.to_str().is_some_and(|name| {
        !name.ends_with(['.', ' '])
            && !name.chars().any(|character| {
                character.is_control()
                    || matches!(
                        character,
                        ':' | '"' | '*' | '?' | '<' | '>' | '|'
                            | '\u{061c}' | '\u{200e}' | '\u{200f}'
                            | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
                    )
            })
    })
}

fn final_path(handle: &File, volume_name: u32) -> Result<PathBuf, LaunchError> {
    let mut buffer = vec![0; PATH_BUFFER_LEN];
    // The handle remains open, and the length is the number of writable UTF-16 units.
    let length = unsafe {
        GetFinalPathNameByHandleW(
            handle.as_raw_handle(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            volume_name,
        )
    } as usize;
    if length == 0 {
        return Err(path_error(io::Error::last_os_error()));
    }
    if length >= buffer.len() {
        return Err(LaunchError::InvalidTarget);
    }
    Ok(PathBuf::from(OsString::from_wide(&buffer[..length])))
}

fn validate_manual(path: &HeldPath) -> Result<(), LaunchError> {
    let name = path
        .dos
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or(LaunchError::InvalidTarget)?;
    if path.link_count != 1
        || crate::plan::is_interpreter(name)
        || !path
            .dos
            .extension()
            .is_some_and(|extension| ordinal_eq(extension, OsStr::new("exe")))
        || path
            .dos
            .components()
            .any(|component| matches!(component, Component::Normal(name) if !valid_component(name)))
    {
        return Err(LaunchError::InvalidTarget);
    }

    // Compare canonical volume paths so that case, DOS short names and alternate
    // drive letters do not hide an executable inside the Windows directory.
    let windows_directory = system_windows_directory()?;
    let mut executable_components = path.volume.components();
    if windows_directory.components().all(|windows| {
        executable_components
            .next()
            .is_some_and(|executable| ordinal_eq(windows.as_os_str(), executable.as_os_str()))
    }) {
        return Err(LaunchError::InvalidTarget);
    }

    validate_binary(&path.dos)
}

fn system_windows_directory() -> Result<PathBuf, LaunchError> {
    let mut buffer = vec![0; PATH_BUFFER_LEN];
    // The length is the number of writable UTF-16 units.
    let length = unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if length == 0 || length as usize >= buffer.len() {
        return Err(LaunchError::DispatchFailed);
    }
    let directory = PathBuf::from(OsString::from_wide(&buffer[..length as usize]));
    let handle = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(directory)
        .map_err(path_error)?;
    final_path(&handle, VOLUME_NAME_GUID)
}

fn validate_binary(path: &Path) -> Result<(), LaunchError> {
    let path = wide(path.as_os_str())?;
    let mut binary_type = 0;
    // The caller holds the verified file open and the path is NUL-terminated.
    if unsafe { GetBinaryTypeW(path.as_ptr(), &mut binary_type) } == 0 {
        return Err(match path_error(io::Error::last_os_error()) {
            LaunchError::DispatchFailed => LaunchError::InvalidTarget,
            error => error,
        });
    }
    if !matches!(binary_type, SCS_32BIT_BINARY | SCS_64BIT_BINARY) {
        return Err(LaunchError::InvalidTarget);
    }
    Ok(())
}

fn confirm_manual(path: &Path) -> Result<(), LaunchError> {
    let path = path
        .as_os_str()
        .to_str()
        .ok_or(LaunchError::InvalidTarget)?;
    let message =
        format!("Autoriser GameForge à lancer cet exécutable avec vos droits actuels ?\n\n{path}");
    let message = wide(OsStr::new(&message))?;
    let title = wide(OsStr::new("GameForge"))?;
    // Only the explicit Yes result authorizes a spawn. No is the default focused button.
    let result = unsafe {
        MessageBoxW(
            null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING | MB_SETFOREGROUND,
        )
    };
    match result {
        IDYES => Ok(()),
        IDNO => Err(LaunchError::Cancelled),
        _ => Err(LaunchError::DispatchFailed),
    }
}

fn spawn_manual(executable: &Path) -> Result<Child, LaunchError> {
    if !executable.is_absolute() {
        return Err(LaunchError::InvalidTarget);
    }
    let working_directory = executable.parent().ok_or(LaunchError::InvalidTarget)?;
    Command::new(executable)
        .current_dir(working_directory)
        .spawn()
        .map_err(path_error)
}

fn ordinal_eq(first: &OsStr, second: &OsStr) -> bool {
    let first: Vec<_> = first.encode_wide().collect();
    let second: Vec<_> = second.encode_wide().collect();
    // Each counted UTF-16 buffer stays alive for the Windows ordinal comparison.
    unsafe {
        CompareStringOrdinal(
            first.as_ptr(),
            first.len() as i32,
            second.as_ptr(),
            second.len() as i32,
            1,
        ) == CSTR_EQUAL
    }
}

fn wide(text: &OsStr) -> Result<Vec<u16>, LaunchError> {
    let mut result: Vec<_> = text.encode_wide().collect();
    if result.contains(&0) {
        return Err(LaunchError::InvalidTarget);
    }
    result.push(0);
    Ok(result)
}

fn path_error(error: io::Error) -> LaunchError {
    match error.raw_os_error().map(|code| code as u32) {
        Some(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => LaunchError::NotInstalled,
        Some(ERROR_ACCESS_DENIED | ERROR_ELEVATION_REQUIRED | ERROR_SHARING_VIOLATION) => {
            LaunchError::AccessDenied
        }
        _ => LaunchError::DispatchFailed,
    }
}

fn client_error(error: LaunchError) -> LaunchError {
    match error {
        LaunchError::InvalidTarget => LaunchError::ClientUntrusted,
        LaunchError::NotInstalled => LaunchError::ClientUnavailable,
        error => error,
    }
}

fn shell_error(error: io::Error, instance: usize) -> LaunchError {
    match error.raw_os_error().map(|code| code as u32) {
        Some(ERROR_NO_ASSOCIATION | ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => {
            LaunchError::ClientUnavailable
        }
        Some(ERROR_ACCESS_DENIED | ERROR_ELEVATION_REQUIRED) => LaunchError::AccessDenied,
        Some(ERROR_CANCELLED) => LaunchError::Cancelled,
        _ => match u32::try_from(instance) {
            Ok(SE_ERR_NOASSOC | SE_ERR_ASSOCINCOMPLETE | SE_ERR_FNF | SE_ERR_PNF) => {
                LaunchError::ClientUnavailable
            }
            Ok(SE_ERR_ACCESSDENIED) => LaunchError::AccessDenied,
            _ => LaunchError::DispatchFailed,
        },
    }
}

#[cfg(test)]
mod fixtures;
