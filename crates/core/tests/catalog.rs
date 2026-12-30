use gameforge_contracts::{GameId, InstallationId};
use gameforge_core::{CatalogError, CatalogGame, CatalogInput, CatalogRepository};
use rusqlite::Connection;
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
            "id": alpha.id, "title": "Alpha", "steamAppId": 42, "executablePath": a
        })
    );
    drop(repo);

    let mut repo = CatalogRepository::open(&db).unwrap();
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
    assert_eq!(edited.executable_path, c.to_str().unwrap());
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
    assert_eq!(version(), 1);
    db.execute_batch("PRAGMA user_version = 2").unwrap();
    assert!(matches!(
        CatalogRepository::open(&path),
        Err(CatalogError::Storage)
    ));
    assert_eq!(version(), 2);
}
