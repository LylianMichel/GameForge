use super::{CatalogError, CatalogGame, CatalogInput, CatalogSource, ImportedGame};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub(super) fn validate(
    id: String,
    input: CatalogInput,
) -> Result<(CatalogGame, String), CatalogError> {
    let title = input.title.trim();
    if !valid_text(title) {
        return Err(CatalogError::InvalidTitle);
    }
    if input.steam_app_id == Some(0) {
        return Err(CatalogError::InvalidSteamAppId);
    }
    let path = Path::new(&input.executable_path);
    if !local(path)
        || !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        || input.executable_path.ends_with(['/', '\\'])
        || input.executable_path.chars().any(char::is_control)
        || path.components().any(|part| match part {
            Component::ParentDir => true,
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                name.contains(':') || name.ends_with(['.', ' '])
            }
            _ => false,
        })
    {
        return Err(CatalogError::InvalidPath);
    }

    // Inspect ancestors first, without following a junction or symbolic link.
    let mut current = PathBuf::new();
    for part in path.components() {
        current.push(part);
        if matches!(part, Component::Prefix(_)) {
            continue;
        }
        let metadata = fs::symlink_metadata(&current).map_err(|_| CatalogError::InvalidPath)?;
        if redirected(&metadata) || (current == path && !metadata.is_file()) {
            return Err(CatalogError::InvalidPath);
        }
    }
    let key = current.to_string_lossy().to_lowercase();
    Ok((
        CatalogGame {
            id,
            title: title.to_owned(),
            executable_path: Some(input.executable_path),
            steam_app_id: input.steam_app_id,
            install_path: None,
            source: CatalogSource::Manual,
            native_id: None,
        },
        key,
    ))
}

pub(super) fn validate_import(
    source: CatalogSource,
    game: &ImportedGame,
) -> Result<(), CatalogError> {
    if !valid_text(game.title.trim()) {
        return Err(CatalogError::InvalidTitle);
    }
    if !valid_text(&game.install_path) {
        return Err(CatalogError::InvalidPath);
    }
    if source == CatalogSource::Steam {
        if !game.native_id.bytes().all(|byte| byte.is_ascii_digit())
            || !game.native_id.parse::<u32>().is_ok_and(|id| id > 0)
        {
            return Err(CatalogError::InvalidSteamAppId);
        }
    } else if !valid_text(&game.native_id) {
        return Err(CatalogError::Storage);
    }
    Ok(())
}

fn valid_text(value: &str) -> bool {
    !value.trim().is_empty() && !value.chars().any(char::is_control)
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
    if !path.is_absolute() {
        return false;
    }
    let root = [letter as u16, b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated UTF-16 drive root, alive throughout this call.
    matches!(
        unsafe { GetDriveTypeW(root.as_ptr()) },
        DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_CDROM | DRIVE_RAMDISK
    )
}

#[cfg(windows)]
fn redirected(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn local(path: &Path) -> bool {
    path.is_absolute() && !path.to_string_lossy().starts_with("//")
}

#[cfg(not(windows))]
fn redirected(metadata: &fs::Metadata) -> bool {
    metadata.is_symlink()
}
