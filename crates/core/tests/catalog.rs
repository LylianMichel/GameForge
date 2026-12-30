use gameforge_contracts::{GameId, InstallationId};
use gameforge_core::{
    CatalogError, CatalogGame, CatalogInput, CatalogRepository, CatalogSource, ImportResult,
    ImportedGame,
};
use rusqlite::{params, Connection};
use std::{fs, path::Path};
use tempfile::tempdir;

fn input(title: &str, path: &Path) -> CatalogInput {
    CatalogInput {
        title: title.into(),
        executable_path: path.to_str().unwrap().into(),
        steam_app_id: None,
    }
}

fn rejected(result: Result<CatalogGame, CatalogError>, code: &str) {
    assert_eq!(result.err().unwrap().code(), code);
}

fn installation_id(db: &Path, game: &CatalogGame) -> InstallationId {
    let value: String = Connection::open(db)
        .unwrap()
        .query_row(
            "SELECT id FROM installations WHERE game_id = ?1",
            [&game.id],
            |r| r.get(0),
        )
        .unwrap();
    value.parse().unwrap()
}

#[test]
fn persists_then_edits_and_deletes_only_catalog_records() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("catalog.db");
    let a = dir.path().join("Alpha.EXE");
    let b = dir.path().join("Beta.exe");
    let c = dir.path().join("Gamma.exe");
    for path in [&a, &b, &c] {
        fs::write(path, b"fixture").unwrap();
    }
    let mut repo = CatalogRepository::open(&db).unwrap();
    assert!(repo.list().unwrap().is_empty());
    let mut first = input(" Alpha ", &a);
    first.steam_app_id = Some(42);
    let alpha = repo.create(first).unwrap();
    let beta = repo.create(input("Beta", &b)).unwrap();
    let game_id: GameId = alpha.id.parse().unwrap();
    let installation = installation_id(&db, &alpha);
    assert_ne!(game_id.to_string(), installation.to_string());
    assert_ne!(beta.id, alpha.id);
    assert_eq!(
        serde_json::to_value(&alpha).unwrap(),
        serde_json::json!({
            "id": alpha.id, "title": "Alpha", "steamAppId": 42, "executablePath": a,
            "source": "manual", "nativeId": null, "installPath": null
        })
    );
    drop(repo);

    let mut repo = CatalogRepository::open(&db).unwrap();
    assert_eq!(repo.get(&alpha.id).unwrap(), alpha);
    rejected(repo.get("steam://run/42"), "not_found");
    rejected(repo.create(input("Duplicate", &a)), "duplicate_path");
    rejected(
        repo.update(&alpha.id, input("Conflict", &b)),
        "duplicate_path",
    );
    assert!(repo.list().unwrap() == [alpha.clone(), beta.clone()]);
    let edited = repo.update(&alpha.id, input("Gamma", &c)).unwrap();
    assert_eq!(edited.id, alpha.id);
    assert_eq!(installation_id(&db, &edited), installation);
    assert_eq!(edited.steam_app_id, None);
    assert_eq!(edited.title, "Gamma");
    assert_eq!(edited.executable_path.as_deref(), c.to_str());
    repo.delete(&beta.id).unwrap();
    assert_eq!(repo.delete(&beta.id), Err(CatalogError::NotFound));
    rejected(repo.update(&beta.id, input("Absent", &b)), "not_found");
    drop(repo);
    assert!(CatalogRepository::open(&db).unwrap().list().unwrap() == [edited]);
    let db = Connection::open(db).unwrap();
    for table in ["games", "installations"] {
        let count: i64 = db
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }
    for path in [&a, &b, &c] {
        assert_eq!(fs::read(path).unwrap(), b"fixture");
    }
}

#[test]
fn rejects_invalid_inputs_without_inserting() {
    let dir = tempdir().unwrap();
    let mut repo = CatalogRepository::open(&dir.path().join("catalog.db")).unwrap();
    let path = dir.path().join("fixture.exe");
    fs::write(&path, b"fixture").unwrap();
    rejected(repo.create(input("  ", &path)), "invalid_title");
    let mut bad = input("Invalid", &path);
    bad.steam_app_id = Some(0);
    rejected(repo.create(bad), "invalid_steam_app_id");
    let folder = dir.path().join("folder.exe");
    fs::create_dir(&folder).unwrap();
    let text = dir.path().join("fixture.txt");
    fs::write(&text, b"fixture").unwrap();
    for invalid in [
        folder.join("..").join("fixture.exe"),
        folder,
        text,
        dir.path().join("missing.exe"),
        "relative.exe".into(),
        r"\\invalid\share\fixture.exe".into(),
        r"\\?\C:\fixture.exe".into(),
        r"\\.\C:\fixture.exe".into(),
    ] {
        rejected(repo.create(input("Invalid", &invalid)), "invalid_path");
    }
    assert!(repo.list().unwrap().is_empty());
}

#[test]
fn migration_rolls_back_on_conflict_and_refuses_newer_schema() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("catalog.db");
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE installations (id TEXT)")
        .unwrap();
    assert!(matches!(
        CatalogRepository::open(&path),
        Err(CatalogError::Storage)
    ));
    assert!(!db.table_exists(None, "games").unwrap());
    db.execute_batch("DROP TABLE installations").unwrap();
    CatalogRepository::open(&path).unwrap();
    let version = || {
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(version(), 3);
    db.execute_batch("PRAGMA user_version = 4").unwrap();
    assert!(matches!(
        CatalogRepository::open(&path),
        Err(CatalogError::Storage)
    ));
    assert_eq!(version(), 4);
}

fn imported(native_id: &str, title: &str, path: &Path) -> ImportedGame {
    ImportedGame {
        native_id: native_id.to_owned(),
        title: title.to_owned(),
        install_path: path.to_str().unwrap().to_owned(),
    }
}

#[test]
fn migrates_version_one_and_keeps_manual_records_editable() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("catalog.db");
    let executable = dir.path().join("fixture.exe");
    fs::write(&executable, b"fixture").unwrap();
    let db = Connection::open(&path).unwrap();
    db.execute_batch(include_str!("../../../migrations/core/001_catalog.sql"))
        .unwrap();
    db.execute(
        "INSERT INTO games (id, title, steam_app_id) VALUES ('old-game', 'alpha', 42)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO installations (id, game_id, executable_path, path_key)
         VALUES ('old-installation', 'old-game', ?1, ?2)",
        params![
            executable.to_str().unwrap(),
            executable.to_str().unwrap().to_lowercase()
        ],
    )
    .unwrap();

    let mut repo = CatalogRepository::open(&path).unwrap();
    assert_eq!(
        db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap(),
        3
    );
    let manual = repo.list().unwrap().pop().unwrap();
    assert_eq!(manual.id, "old-game");
    assert_eq!(manual.source, CatalogSource::Manual);
    assert_eq!(manual.native_id, None);
    assert_eq!(manual.install_path, None);
    assert_eq!(manual.steam_app_id, Some(42));
    assert_eq!(manual.executable_path.as_deref(), executable.to_str());

    repo.import(CatalogSource::Steam, &[imported("42", "Alpha", dir.path())])
        .unwrap();
    let rows = repo.list().unwrap();
    assert_eq!(rows.len(), 2);
    let mut ids = rows.iter().map(|row| row.id.as_str());
    assert!(ids.next().unwrap() < ids.next().unwrap());
    assert!(rows.contains(&manual));
    let steam = rows.into_iter().find(|row| row.id != manual.id).unwrap();
    assert_eq!(
        serde_json::to_value(&steam).unwrap(),
        serde_json::json!({
            "id": steam.id, "title": "Alpha", "steamAppId": 42, "executablePath": null,
            "source": "steam", "nativeId": "42", "installPath": dir.path()
        })
    );
    rejected(
        repo.update(&steam.id, input("Cannot edit import", &executable)),
        "not_found",
    );
    let edited = repo
        .update(&manual.id, input("Updated", &executable))
        .unwrap();
    let original_installation_id: String = db
        .query_row(
            "SELECT id FROM installations WHERE game_id = ?1",
            [&manual.id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(original_installation_id, "old-installation");
    repo.delete(&steam.id).unwrap();
    assert_eq!(repo.delete(&steam.id), Err(CatalogError::NotFound));
    assert!(repo.list().unwrap() == [edited]);
    assert_eq!(fs::read(&executable).unwrap(), b"fixture");
}

#[test]
fn imports_once_per_source_native_id_and_install_path() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("catalog.db");
    let first_install = dir.path().join("first");
    let second_install = dir.path().join("second");
    let mut repo = CatalogRepository::open(&path).unwrap();
    let first = repo
        .import(
            CatalogSource::Steam,
            &[
                imported("42", "First title", &first_install),
                imported("42", "Duplicate title", &first_install),
                imported("42", "Other installation", &second_install),
            ],
        )
        .unwrap();
    assert_eq!(first.added, 2);
    assert_eq!(first.already_present, 1);
    assert_eq!(
        serde_json::to_value(&first).unwrap(),
        serde_json::json!({"added": 2, "alreadyPresent": 1})
    );
    let original = repo.list().unwrap();
    drop(repo);

    let mut repo = CatalogRepository::open(&path).unwrap();
    assert_eq!(
        repo.import(
            CatalogSource::Steam,
            &[
                imported("42", "Repeat", &first_install),
                imported("42", "Repeat", &second_install),
            ],
        ),
        Ok(ImportResult {
            added: 0,
            already_present: 2,
        })
    );
    assert!(repo.list().unwrap() == original);

    repo.import(
        CatalogSource::Epic,
        &[imported("42", "Epic", &first_install)],
    )
    .unwrap();
    let rows = repo.list().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].source, CatalogSource::Epic);
    assert_eq!(rows[0].steam_app_id, None);
    assert_eq!(rows[0].native_id.as_deref(), Some("42"));
    assert_eq!(rows[0].executable_path, None);
}

#[test]
fn rolls_back_import_if_any_record_is_invalid() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("catalog.db");
    let mut repo = CatalogRepository::open(&path).unwrap();
    repo.import(
        CatalogSource::Steam,
        &[imported("1", "Existing", dir.path())],
    )
    .unwrap();
    let before = repo.list().unwrap();
    assert_eq!(
        repo.import(
            CatalogSource::Steam,
            &[
                imported("2", "New", dir.path()),
                imported("4294967296", "Invalid Steam ID", dir.path()),
            ],
        ),
        Err(CatalogError::InvalidSteamAppId)
    );
    assert!(repo.list().unwrap() == before);
}
