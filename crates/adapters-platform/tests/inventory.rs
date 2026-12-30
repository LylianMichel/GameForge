use gameforge_adapters_platform::{scan, Source, Status};
use serde_json::{json, Value};
use std::{fs, path::Path};

const STEAM: &str = include_str!("../../../tests/fixtures/platform/steam/appmanifest_12345.acf");
const EPIC: &str = include_str!("../../../tests/fixtures/platform/epic/fixture.item");

fn epic_item(root: &Path) -> Vec<u8> {
    let mut item: Value = serde_json::from_str(EPIC).unwrap();
    item["InstallLocation"] = json!(root);
    serde_json::to_vec(&item).unwrap()
}

#[test]
fn valid_steam_manifest_survives_truncated_neighbour_and_absent_epic() {
    let temp = tempfile::tempdir().unwrap();
    let steam = temp.path().join("steamapps");
    let app = steam.join("common").join("SteamFixture");
    fs::create_dir_all(&app).unwrap();
    fs::write(steam.join("appmanifest_12345.acf"), STEAM).unwrap();
    fs::write(steam.join("appmanifest_12346.acf"), "\"AppState\" {").unwrap();
    fs::write(steam.join("appmanifest_12347.acf"), STEAM).unwrap();
    fs::write(steam.join("config.vdf"), "unrelated").unwrap();
    let report = scan(Source::Steam, &steam, None);
    assert_eq!(report.status, Status::Partial);
    assert_eq!(report.skipped_entries, 2);
    assert_eq!(report.games.len(), 1);
    assert_eq!(report.games[0].native_id, "12345");
    assert_eq!(
        fs::canonicalize(&report.games[0].install_path).unwrap(),
        fs::canonicalize(app).unwrap()
    );
    assert_eq!(
        scan(Source::Epic, &temp.path().join("Manifests"), None).status,
        Status::Unavailable
    );
}

#[test]
fn epic_requires_an_existing_installation_under_the_selected_root() {
    let temp = tempfile::tempdir().unwrap();
    let epic = temp.path().join("Manifests");
    let chosen = temp.path().join("Games");
    let installation = chosen.join("EpicFixture");
    let elsewhere = temp.path().join("GamesExtra").join("Unchosen");
    fs::create_dir(&epic).unwrap();
    fs::create_dir_all(&installation).unwrap();
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(epic.join("good.item"), epic_item(&installation)).unwrap();
    let mut renamed: Value = serde_json::from_slice(&epic_item(&installation)).unwrap();
    renamed["DisplayName"] = json!("Second titre pour la même installation");
    fs::write(epic.join("duplicate.item"), renamed.to_string()).unwrap();
    fs::write(epic.join("outside.item"), epic_item(&elsewhere)).unwrap();
    fs::write(
        epic.join("missing.item"),
        epic_item(&chosen.join("Missing")),
    )
    .unwrap();
    let report = scan(Source::Epic, &epic, Some(&chosen));
    assert_eq!(report.status, Status::Partial);
    assert_eq!(report.skipped_entries, 2);
    assert_eq!(report.games.len(), 1);
    assert_eq!(report.games[0].native_id, "EpicFixture");
    assert_eq!(report.games[0].title, "Fixture Epic");
    assert_eq!(
        fs::canonicalize(&report.games[0].install_path).unwrap(),
        fs::canonicalize(installation).unwrap()
    );
    assert_eq!(scan(Source::Epic, &epic, None).status, Status::Unavailable);
}

#[test]
fn scan_rejects_oversized_manifest_without_writing_in_the_library() {
    let temp = tempfile::tempdir().unwrap();
    let steam = temp.path().join("steamapps");
    fs::create_dir(&steam).unwrap();
    let manifest = steam.join("appmanifest_12345.acf");
    let data = " ".repeat(512 * 1024 + 1);
    fs::write(&manifest, &data).unwrap();
    let report = scan(Source::Steam, &steam, None);
    assert_eq!(report.status, Status::Partial);
    assert_eq!(report.skipped_entries, 1);
    assert!(report.games.is_empty());
    assert_eq!(fs::read_to_string(manifest).unwrap(), data);
}

#[cfg(windows)]
#[test]
fn steam_accepts_a_short_name_for_a_library_ancestor() {
    use std::{
        ffi::OsString,
        os::windows::ffi::{OsStrExt, OsStringExt},
        path::PathBuf,
    };
    use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;

    let temp = tempfile::Builder::new()
        .prefix("GameForge inventory fixture ")
        .tempdir()
        .unwrap();
    let long_path: Vec<u16> = temp.path().as_os_str().encode_wide().chain([0]).collect();
    let mut buffer = vec![0u16; 32768];
    // SAFETY: the input is NUL-terminated and the output buffer is writable.
    let len =
        unsafe { GetShortPathNameW(long_path.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32) }
            as usize;
    assert!(len > 0 && len < buffer.len());
    let short_path = PathBuf::from(OsString::from_wide(&buffer[..len]));
    if short_path.file_name() == temp.path().file_name() {
        // The volume does not generate short names.
        return;
    }

    let steam = short_path.join("steamapps");
    fs::create_dir_all(steam.join("common").join("SteamFixture")).unwrap();
    fs::write(steam.join("appmanifest_12345.acf"), STEAM).unwrap();
    let report = scan(Source::Steam, &steam, None);
    assert_eq!(report.status, Status::Complete);
    assert_eq!(report.games.len(), 1);
    let long_report = scan(Source::Steam, &temp.path().join("steamapps"), None);
    assert_eq!(
        long_report.games[0].install_path,
        report.games[0].install_path
    );
}
