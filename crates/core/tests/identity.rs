use gameforge_core::{
    CatalogGame, CatalogGroup, CatalogInput, CatalogRepository, CatalogSource, ImportResult,
    ImportedGame,
};
use rusqlite::{params, Connection};
use std::{fs, path::Path};
use tempfile::tempdir;

#[test]
fn relocates_legacy_steam_id_aliases_at_both_paths() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("catalog.db");
    let previous = dir.path().join("previous");
    let next = dir.path().join("next");
    let unrelated = dir.path().join("unrelated");
    let db = Connection::open(&db_path).unwrap();
    for migration in [
        include_str!("../../../migrations/core/001_catalog.sql"),
        include_str!("../../../migrations/core/002_imported_games.sql"),
    ] {
        db.execute_batch(migration).unwrap();
    }
    db.execute(
        "INSERT INTO imported_games VALUES
         ('original', 'steam', '42', 'Original title', ?1),
         ('old-alias', 'steam', '042', 'Legacy alias', ?1),
         ('new-canonical', 'steam', '42', 'Canonical destination', ?2),
         ('new-alias', 'steam', '042', 'Alias destination', ?2),
         ('other-path', 'steam', '42', 'Another installation', ?3)",
        params![
            previous.to_str().unwrap(),
            next.to_str().unwrap(),
            unrelated.to_str().unwrap()
        ],
    )
    .unwrap();

    let mut repo = CatalogRepository::open(&db_path).unwrap();
    repo.relocate("original", "new-alias").unwrap();
    let rows = repo.list().unwrap();
    assert_eq!(rows.len(), 2);
    let moved = install_at(&rows, &next);
    assert_eq!(moved.id, "original");
    assert_eq!(moved.title, "Original title");
    assert_eq!(install_at(&rows, &unrelated).id, "other-path");
}

fn imported(native_id: &str, title: &str, path: &Path) -> ImportedGame {
    ImportedGame {
        native_id: native_id.into(),
        title: title.into(),
        install_path: path.to_str().unwrap().into(),
    }
}

fn manual(title: &str, path: &Path, steam_app_id: Option<u32>) -> CatalogInput {
    CatalogInput {
        title: title.into(),
        executable_path: path.to_str().unwrap().into(),
        steam_app_id,
    }
}

fn group_for<'a>(groups: &'a [CatalogGroup], entry_id: &str) -> &'a CatalogGroup {
    groups
        .iter()
        .find(|group| group.entries.iter().any(|entry| entry.id == entry_id))
        .unwrap()
}

fn install_at<'a>(rows: &'a [CatalogGame], path: &Path) -> &'a CatalogGame {
    rows.iter()
        .find(|row| row.install_path.as_deref() == path.to_str())
        .unwrap()
}

#[test]
fn groups_platform_installs_and_explicit_manual_steam_ids() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("catalog.db");
    let executable = dir.path().join("manual.exe");
    let fallback_executable = dir.path().join("fallback.exe");
    fs::write(&executable, b"fixture").unwrap();
    fs::write(&fallback_executable, b"fixture").unwrap();
    let mut repo = CatalogRepository::open(&db).unwrap();
    let explicit = repo
        .create(manual("Shared", &executable, Some(42)))
        .unwrap();
    let fallback = repo
        .create(manual("Shared", &fallback_executable, None))
        .unwrap();
    let steam_a = dir.path().join("steam-a");
    let steam_b = dir.path().join("steam-b");
    let epic = dir.path().join("epic");
    repo.import(
        CatalogSource::Steam,
        &[
            imported("42", "Shared", &steam_a),
            imported("42", "Renamed", &steam_b),
        ],
    )
    .unwrap();
    repo.import(CatalogSource::Epic, &[imported("42", "Shared", &epic)])
        .unwrap();

    let rows = repo.list().unwrap();
    let groups = repo.groups().unwrap();
    assert_eq!(groups.len(), 3);
    let steam_group = group_for(&groups, &explicit.id);
    assert_eq!(steam_group.entries.len(), 3);
    for path in [&steam_a, &steam_b] {
        assert_eq!(
            group_for(&groups, &install_at(&rows, path).id).id,
            steam_group.id
        );
    }
    let epic_group = group_for(&groups, &install_at(&rows, &epic).id);
    let fallback_group = group_for(&groups, &fallback.id);
    assert_ne!(epic_group.id, steam_group.id);
    assert_ne!(fallback_group.id, steam_group.id);
    assert!(groups.iter().all(|group| group.title_collision));
}

#[test]
fn resolves_title_collision_only_after_explicit_link_and_can_unlink() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("catalog.db");
    let mut repo = CatalogRepository::open(&db).unwrap();
    let steam = dir.path().join("steam");
    let second_steam = dir.path().join("second-steam");
    let epic = dir.path().join("epic");
    repo.import(
        CatalogSource::Steam,
        &[
            imported("41", "Example", &steam),
            imported("41", "Example", &second_steam),
        ],
    )
    .unwrap();
    repo.import(
        CatalogSource::Epic,
        &[imported("edition", "example", &epic)],
    )
    .unwrap();
    let original_rows = repo.list().unwrap();
    let steam_id = &install_at(&original_rows, &steam).id;
    let second_steam_id = &install_at(&original_rows, &second_steam).id;
    let epic_id = &install_at(&original_rows, &epic).id;
    let groups = repo.groups().unwrap();
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|group| group.title_collision));
    let keep_id = &group_for(&groups, steam_id).id;
    repo.link_groups(keep_id, &group_for(&groups, epic_id).id)
        .unwrap();
    let linked_id = group_for(&repo.groups().unwrap(), steam_id).id.clone();
    drop(repo);

    let mut repo = CatalogRepository::open(&db).unwrap();
    let linked = repo.groups().unwrap();
    assert_eq!(linked.len(), 1);
    assert_eq!(linked[0].id, linked_id);
    assert_eq!(linked[0].entries.len(), 3);
    assert!(!linked[0].title_collision);
    assert_eq!(repo.list().unwrap(), original_rows);
    repo.unlink_identity(steam_id).unwrap();
    drop(repo);

    let repo = CatalogRepository::open(&db).unwrap();
    let separated = repo.groups().unwrap();
    assert_eq!(separated.len(), 2);
    assert!(separated.iter().all(|group| group.title_collision));
    assert_eq!(
        group_for(&separated, steam_id).id,
        group_for(&separated, second_steam_id).id
    );
    assert_eq!(repo.list().unwrap(), original_rows);
}

#[test]
fn relocates_steam_and_epic_installations_without_pruning_catalog() {
    for (source, other_source) in [
        (CatalogSource::Steam, CatalogSource::Epic),
        (CatalogSource::Epic, CatalogSource::Steam),
    ] {
        let dir = tempdir().unwrap();
        let db = dir.path().join("catalog.db");
        let old_path = dir.path().join("old");
        let new_path = dir.path().join("new");
        let other_game_path = dir.path().join("other-game");
        let other_source_path = dir.path().join("other-source");
        let mut repo = CatalogRepository::open(&db).unwrap();
        repo.import(
            source,
            &[
                imported("42", "Original title", &old_path),
                imported("42", "Rescan title", &new_path),
                imported("43", "Other title", &other_game_path),
            ],
        )
        .unwrap();
        repo.import(
            other_source,
            &[imported("42", "Other platform", &other_source_path)],
        )
        .unwrap();
        let initial = repo.list().unwrap();
        let old = install_at(&initial, &old_path);
        let new = install_at(&initial, &new_path);
        let other_game = install_at(&initial, &other_game_path);
        let other_platform = install_at(&initial, &other_source_path);
        assert!(repo.relocate(&old.id, &other_game.id).is_err());
        assert!(repo.relocate(&old.id, &other_platform.id).is_err());
        assert!(repo.relocate(&old.id, "missing").is_err());
        assert_eq!(repo.list().unwrap(), initial);

        repo.relocate(&old.id, &new.id).unwrap();
        drop(repo);

        let mut repo = CatalogRepository::open(&db).unwrap();
        let moved = repo.list().unwrap();
        assert_eq!(moved.len(), 3);
        let relocated = install_at(&moved, &new_path);
        assert_eq!(relocated.id, old.id);
        assert_eq!(relocated.source, old.source);
        assert_eq!(relocated.native_id, old.native_id);
        assert_eq!(relocated.steam_app_id, old.steam_app_id);
        assert!(moved.contains(other_game));
        assert!(moved.contains(other_platform));
        assert!(!moved.iter().any(|row| row.id == new.id));
        assert_eq!(
            repo.import(source, &[imported("42", "Repeat scan", &new_path)]),
            Ok(ImportResult {
                added: 0,
                already_present: 1,
            })
        );
        assert_eq!(
            repo.import(source, &[]),
            Ok(ImportResult {
                added: 0,
                already_present: 0,
            })
        );
        assert_eq!(repo.list().unwrap(), moved);
    }
}

#[test]
fn migrates_version_two_with_existing_provenance_and_manual_installations() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("catalog.db");
    let executable = dir.path().join("manual.exe");
    let edited_executable = dir.path().join("edited.exe");
    let steam_path = dir.path().join("steam");
    let epic_path = dir.path().join("epic");
    fs::write(&executable, b"fixture").unwrap();
    fs::write(&edited_executable, b"fixture").unwrap();
    let db = Connection::open(&db_path).unwrap();
    db.execute_batch(include_str!("../../../migrations/core/001_catalog.sql"))
        .unwrap();
    db.execute_batch(include_str!(
        "../../../migrations/core/002_imported_games.sql"
    ))
    .unwrap();
    db.execute_batch("INSERT INTO games VALUES ('manual-entry', 'Legacy', 42)")
        .unwrap();
    db.execute(
        "INSERT INTO installations VALUES ('original-installation', 'manual-entry', ?1, ?2)",
        params![
            executable.to_str().unwrap(),
            executable.to_str().unwrap().to_lowercase()
        ],
    )
    .unwrap();
    db.execute(
        "INSERT INTO imported_games VALUES
         ('steam-entry', 'steam', '42', 'Legacy', ?1),
         ('epic-entry', 'epic', '42', 'Legacy', ?2)",
        params![steam_path.to_str().unwrap(), epic_path.to_str().unwrap()],
    )
    .unwrap();

    let mut repo = CatalogRepository::open(&db_path).unwrap();
    assert_eq!(
        db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap(),
        3
    );
    let rows = repo.list().unwrap();
    assert_eq!(rows.len(), 3);
    let legacy_manual = rows.iter().find(|row| row.id == "manual-entry").unwrap();
    assert_eq!(legacy_manual.source, CatalogSource::Manual);
    assert_eq!(legacy_manual.steam_app_id, Some(42));
    assert_eq!(
        legacy_manual.executable_path.as_deref(),
        executable.to_str()
    );
    for (id, source, path) in [
        ("steam-entry", CatalogSource::Steam, &steam_path),
        ("epic-entry", CatalogSource::Epic, &epic_path),
    ] {
        let row = install_at(&rows, path);
        assert_eq!(row.id, id);
        assert_eq!(row.source, source);
        assert_eq!(row.native_id.as_deref(), Some("42"));
    }
    let groups = repo.groups().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(
        group_for(&groups, "manual-entry").id,
        group_for(&groups, "steam-entry").id
    );
    let updated = repo
        .update("manual-entry", manual("Edited", &edited_executable, None))
        .unwrap();
    assert_eq!(updated.id, legacy_manual.id);
    let installation_id: String = db
        .query_row(
            "SELECT id FROM installations WHERE game_id = 'manual-entry'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(installation_id, "original-installation");
    repo.delete("manual-entry").unwrap();
    assert_eq!(repo.list().unwrap().len(), 2);
    assert_eq!(fs::read(&executable).unwrap(), b"fixture");
    assert_eq!(fs::read(&edited_executable).unwrap(), b"fixture");
}
