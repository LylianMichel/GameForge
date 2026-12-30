use std::fs::{self, File, Metadata, OpenOptions};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

const MAX_MANIFEST_BYTES: u64 = 512 * 1024;

pub(super) fn valid_component(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        && !matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        && !["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
}

pub(super) fn within(path: &Path, root: &Path) -> bool {
    let mut parts = path.components();
    for base in root.components() {
        // Windows also supports case-sensitive directories. Do not elide spelling differences.
        if parts.next() != Some(base) {
            return false;
        }
    }
    parts.next().is_some()
}

pub(super) fn within_chosen(path: &Path, chosen: &Path, resolved: &Path) -> bool {
    if within(path, chosen) || within(path, resolved) {
        return true;
    }

    #[cfg(windows)]
    {
        // Check a possible case alias of the approved root before inspecting its
        // descendants. Windows can distinguish otherwise identical spellings.
        let mut candidate = PathBuf::new();
        let mut parts = path.components();
        for expected in resolved.components() {
            let Some(actual) = parts.next() else {
                return false;
            };
            if !actual
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(&expected.as_os_str().to_string_lossy())
            {
                return false;
            }
            candidate.push(actual);
        }
        parts.next().is_some() && stable_dir(&candidate).as_deref() == Some(resolved)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub(super) fn safe_dir(path: &Path) -> bool {
    if !local(path) {
        return false;
    }
    let mut current = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) if !name.to_str().is_some_and(valid_component) => return false,
            Component::ParentDir | Component::CurDir => return false,
            Component::Prefix(_) => {
                current.push(part);
                continue;
            }
            _ => (),
        }
        current.push(part);
        if !fs::symlink_metadata(&current).is_ok_and(|info| info.is_dir() && !redirected(&info)) {
            return false;
        }
    }
    true
}

#[cfg(windows)]
pub(super) fn guard_dir(path: &Path) -> Result<Vec<File>, ()> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY,
        FILE_SHARE_READ, FILE_SHARE_WRITE,
    };
    if !local(path) {
        return Err(());
    }
    let mut current = PathBuf::new();
    let mut handles = Vec::new();
    for part in path.components() {
        current.push(part);
        match part {
            Component::Prefix(_) | Component::RootDir => continue,
            Component::Normal(name) if name.to_str().is_some_and(valid_component) => (),
            _ => return Err(()),
        }
        // Deny deletion sharing while the scan is active, so checked ancestors cannot
        // be renamed or replaced between validation and enumeration.
        let directory = OpenOptions::new()
            .access_mode(FILE_LIST_DIRECTORY)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&current)
            .map_err(|_| ())?;
        let info = directory.metadata().map_err(|_| ())?;
        if !info.is_dir() || redirected(&info) {
            return Err(());
        }
        handles.push(directory);
    }
    Ok(handles)
}

#[cfg(not(windows))]
pub(super) fn guard_dir(path: &Path) -> Result<(), ()> {
    safe_dir(path).then_some(()).ok_or(())
}

pub(super) fn stable_dir(path: &Path) -> Option<PathBuf> {
    let _guard = guard_dir(path).ok()?;
    let resolved = fs::canonicalize(path).ok()?;
    #[cfg(windows)]
    let resolved = PathBuf::from(resolved.to_str()?.strip_prefix(r"\\?\")?);
    local(&resolved).then_some(resolved)
}

pub(super) fn read_manifest(root: &Path, name: &str) -> Result<String, ()> {
    if !valid_component(name) || !safe_dir(root) {
        return Err(());
    }
    let path = root.join(name);
    let info = fs::symlink_metadata(&path).map_err(|_| ())?;
    if !info.is_file() || redirected(&info) || info.len() > MAX_MANIFEST_BYTES {
        return Err(());
    }
    let file = open_manifest(&path)?;
    let info = file.metadata().map_err(|_| ())?;
    if !info.is_file() || redirected(&info) || info.len() > MAX_MANIFEST_BYTES {
        return Err(());
    }
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(());
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| ())?;
    Ok(text.strip_prefix('\u{feff}').unwrap_or(text).to_owned())
}

#[cfg(windows)]
fn open_manifest(path: &Path) -> Result<File, ()> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, GetFinalPathNameByHandleW, BY_HANDLE_FILE_INFORMATION,
        FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OPEN_REPARSE_POINT,
    };

    let file = OpenOptions::new()
        .read(true)
        .attributes(FILE_ATTRIBUTE_NORMAL)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|_| ())?;
    let mut information = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // SAFETY: the live file handle and writable structure remain valid during the call.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) } == 0 {
        return Err(());
    }
    // SAFETY: GetFileInformationByHandle returned success and initialized the structure.
    if unsafe { information.assume_init() }.nNumberOfLinks != 1 {
        return Err(());
    }
    let mut buffer = vec![0u16; 32768];
    // SAFETY: the live file handle and writable buffer remain valid through the call.
    let length = unsafe {
        GetFinalPathNameByHandleW(
            file.as_raw_handle(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            0,
        )
    } as usize;
    if length == 0 || length >= buffer.len() {
        return Err(());
    }
    let actual = String::from_utf16(&buffer[..length]).map_err(|_| ())?;
    // The guarded parent may have been supplied through an NTFS short name.
    // Resolve the parent like Windows resolves the open handle, then check the
    // exact manifest name returned by directory enumeration.
    let parent = path.parent().ok_or(())?;
    let expected = fs::canonicalize(parent)
        .map_err(|_| ())?
        .join(path.file_name().ok_or(())?);
    if Path::new(&actual) != expected {
        return Err(());
    }
    Ok(file)
}

#[cfg(not(windows))]
fn open_manifest(path: &Path) -> Result<File, ()> {
    OpenOptions::new().read(true).open(path).map_err(|_| ())
}

#[cfg(windows)]
fn local(path: &Path) -> bool {
    use std::path::Prefix;
    use windows_sys::Win32::{
        Storage::FileSystem::GetDriveTypeW,
        System::WindowsProgramming::{DRIVE_CDROM, DRIVE_FIXED, DRIVE_RAMDISK, DRIVE_REMOVABLE},
    };
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return false;
    };
    let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated drive root, alive throughout this call.
    path.is_absolute()
        && matches!(
            unsafe { GetDriveTypeW(root.as_ptr()) },
            DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_CDROM | DRIVE_RAMDISK
        )
}

#[cfg(not(windows))]
fn local(path: &Path) -> bool {
    path.is_absolute() && !path.to_string_lossy().starts_with("//")
}

#[cfg(windows)]
fn redirected(info: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn redirected(info: &Metadata) -> bool {
    info.is_symlink()
}
