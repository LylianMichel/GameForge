use super::{
    associated_executable, dispatch, hold_local_path, launch_manual, validate_manual, wide,
    PathKind,
};
use crate::{ApprovedTarget, LaunchError};
use std::{env, ffi::OsStr, fs, path::Path, process::Command};

#[test]
fn launches_native_fixture_from_unicode_path_without_arguments() {
    let temp = tempfile::tempdir().unwrap();
    let directory = temp.path().join("Jeu de recette été 電");
    fs::create_dir(&directory).unwrap();
    let executable = directory.join("Fixture sûre.exe");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/launch/marker.rs");
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let target = if cfg!(target_arch = "aarch64") {
        "aarch64-pc-windows-msvc"
    } else {
        "x86_64-pc-windows-msvc"
    };
    let output = Command::new(rustc)
        .args(["--target", target, "--crate-name", "fixture_launch", "-o"])
        .arg(&executable)
        .arg(fixture)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let marker = directory.join("lancement-reussi.txt");
    let mut consent_requested = false;
    let declined = launch_manual(&executable, |path| {
        consent_requested = true;
        assert_eq!(path, fs::canonicalize(&executable).unwrap());
        Err(LaunchError::Cancelled)
    });
    assert!(matches!(declined, Err(LaunchError::Cancelled)));
    assert!(consent_requested);
    assert!(!marker.exists());

    let mut child = launch_manual(&executable, |path| {
        assert_eq!(path, fs::canonicalize(&executable).unwrap());
        Ok(())
    })
    .expect("spawn the compiled fixture");
    assert!(child.wait().unwrap().success());
    assert_eq!(fs::read_to_string(marker).unwrap(), "fixture locale");
}

#[test]
fn missing_catalog_executable_is_rejected_before_confirmation() {
    let temp = tempfile::tempdir().unwrap();
    let target = ApprovedTarget::Manual {
        executable: temp.path().join("absent.exe"),
    };
    assert_eq!(dispatch(target), Err(LaunchError::NotInstalled));
}

#[test]
fn executable_extension_alone_does_not_authorize_a_file() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("text.exe");
    fs::write(&path, "fixture non exécutable").unwrap();
    let verified = hold_local_path(&path, PathKind::Executable).unwrap();
    assert_eq!(validate_manual(&verified), Err(LaunchError::InvalidTarget));
}

#[test]
fn unregistered_fixture_protocol_reports_client_unavailable() {
    let verb = wide(OsStr::new("open")).unwrap();
    assert_eq!(
        associated_executable("gameforge-fixture-unregistered-1e4ce28", &verb),
        Err(LaunchError::ClientUnavailable)
    );
}

#[test]
fn directory_reparse_point_is_rejected_when_symlinks_are_available() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("real");
    let alias = temp.path().join("alias");
    fs::create_dir(&target).unwrap();
    if let Err(error) = std::os::windows::fs::symlink_dir(&target, &alias) {
        // Some Windows runners lack symlink creation rights.
        if error.raw_os_error() == Some(1314) {
            return;
        }
        panic!("create isolated symlink: {error}");
    }

    assert!(matches!(
        hold_local_path(&alias, PathKind::Directory),
        Err(LaunchError::InvalidTarget)
    ));
}
