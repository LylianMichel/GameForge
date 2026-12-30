mod validation;

use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogInput {
    pub title: String,
    pub executable_path: String,
    pub steam_app_id: Option<u32>,
}

#[derive(Deserialize, Serialize, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CatalogGame {
    pub id: String,
    pub title: String,
    pub executable_path: Option<String>,
    pub steam_app_id: Option<u32>,
    pub install_path: Option<String>,
    pub source: CatalogSource,
    pub native_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum CatalogSource {
    Manual,
    Steam,
    Epic,
}

pub struct ImportedGame {
    pub native_id: String,
    pub title: String,
    pub install_path: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub added: usize,
    pub already_present: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CatalogError {
    InvalidTitle,
    InvalidPath,
    InvalidSteamAppId,
    DuplicatePath,
    NotFound,
    Storage,
}

impl CatalogError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidTitle => "invalid_title",
            Self::InvalidPath => "invalid_path",
            Self::InvalidSteamAppId => "invalid_steam_app_id",
            Self::DuplicatePath => "duplicate_path",
            Self::NotFound => "not_found",
            Self::Storage => "storage_error",
        }
    }
}

impl From<rusqlite::Error> for CatalogError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

pub struct CatalogRepository {
    db: Connection,
}

impl CatalogRepository {
    pub fn open(path: &Path) -> Result<Self, CatalogError> {
        let mut db = Connection::open(path)?;
        db.pragma_update(None, "foreign_keys", true)?;
        match db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))? {
            2 => return Ok(Self { db }),
            0 | 1 => (),
            _ => return Err(CatalogError::Storage),
        }

        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        // A concurrent first open may have completed the migration while this one waited.
        let version = tx.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
        match version {
            0 => tx.execute_batch(include_str!("../../../migrations/core/001_catalog.sql"))?,
            1 | 2 => (),
            _ => return Err(CatalogError::Storage),
        }
        if version < 2 {
            tx.execute_batch(include_str!(
                "../../../migrations/core/002_imported_games.sql"
            ))?;
        }
        tx.commit()?;
        Ok(Self { db })
    }

    pub fn list(&self) -> Result<Vec<CatalogGame>, CatalogError> {
        let mut stmt = self.db.prepare(
            "SELECT id, title, executable_path, steam_app_id, install_path, source, native_id
             FROM (
                 SELECT g.id, g.title, i.executable_path, g.steam_app_id,
                        NULL AS install_path, 'manual' AS source, NULL AS native_id
                 FROM games g JOIN installations i ON i.game_id = g.id
                 UNION ALL
                 SELECT id, title, NULL,
                        CASE WHEN source = 'steam' THEN CAST(native_id AS INTEGER) END,
                        install_path, source, native_id
                 FROM imported_games
             )
             ORDER BY title COLLATE NOCASE, id",
        )?;
        let rows = stmt.query_map([], |row| {
            let source = match row.get::<_, String>(5)?.as_str() {
                "manual" => CatalogSource::Manual,
                "steam" => CatalogSource::Steam,
                "epic" => CatalogSource::Epic,
                _ => return Err(rusqlite::Error::InvalidQuery),
            };
            Ok(CatalogGame {
                id: row.get(0)?,
                title: row.get(1)?,
                executable_path: row.get(2)?,
                steam_app_id: row.get(3)?,
                install_path: row.get(4)?,
                source,
                native_id: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn create(&mut self, input: CatalogInput) -> Result<CatalogGame, CatalogError> {
        let (game, key) = validation::validate(Uuid::new_v4().to_string(), input)?;
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO games (id, title, steam_app_id) VALUES (?1, ?2, ?3)",
            params![game.id, game.title, game.steam_app_id],
        )?;
        if tx.execute(
            "INSERT INTO installations (id, game_id, executable_path, path_key)
             VALUES (?1, ?2, ?3, ?4) ON CONFLICT(path_key) DO NOTHING",
            params![
                Uuid::new_v4().to_string(),
                game.id,
                game.executable_path,
                key
            ],
        )? == 0
        {
            return Err(CatalogError::DuplicatePath);
        }
        tx.commit()?;
        Ok(game)
    }

    pub fn update(&mut self, id: &str, input: CatalogInput) -> Result<CatalogGame, CatalogError> {
        let (game, key) = validation::validate(id.to_owned(), input)?;
        let tx = self.db.transaction()?;
        if tx.execute(
            "UPDATE games SET title = ?2, steam_app_id = ?3 WHERE id = ?1",
            params![game.id, game.title, game.steam_app_id],
        )? == 0
        {
            return Err(CatalogError::NotFound);
        }
        if tx.execute(
            "UPDATE OR IGNORE installations SET executable_path = ?2, path_key = ?3 WHERE game_id = ?1",
            params![game.id, game.executable_path, key],
        )? == 0 {
            return Err(CatalogError::DuplicatePath);
        }
        tx.commit()?;
        Ok(game)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), CatalogError> {
        let tx = self.db.transaction()?;
        if tx.execute("DELETE FROM games WHERE id = ?1", [id])? == 0
            && tx.execute("DELETE FROM imported_games WHERE id = ?1", [id])? == 0
        {
            return Err(CatalogError::NotFound);
        }
        tx.commit()?;
        Ok(())
    }

    pub fn import(
        &mut self,
        source: CatalogSource,
        games: &[ImportedGame],
    ) -> Result<ImportResult, CatalogError> {
        let source_key = match source {
            CatalogSource::Manual => return Err(CatalogError::Storage),
            CatalogSource::Steam => "steam",
            CatalogSource::Epic => "epic",
        };
        let tx = self.db.transaction()?;
        let mut added = 0;
        {
            let mut insert = tx.prepare(
                "INSERT INTO imported_games (id, source, native_id, title, install_path)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(source, native_id, install_path) DO NOTHING",
            )?;
            for game in games {
                validation::validate_import(source, game)?;
                added += insert.execute(params![
                    Uuid::new_v4().to_string(),
                    source_key,
                    game.native_id,
                    game.title.trim(),
                    game.install_path,
                ])?;
            }
        }
        tx.commit()?;
        Ok(ImportResult {
            added,
            already_present: games.len() - added,
        })
    }
}
