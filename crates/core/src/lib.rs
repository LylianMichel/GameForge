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
    pub executable_path: String,
    pub steam_app_id: Option<u32>,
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
            1 => return Ok(Self { db }),
            0 => (),
            _ => return Err(CatalogError::Storage),
        }

        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        // A concurrent first open may have completed the migration while this one waited.
        match tx.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))? {
            0 => tx.execute_batch(include_str!("../../../migrations/core/001_catalog.sql"))?,
            1 => (),
            _ => return Err(CatalogError::Storage),
        }
        tx.commit()?;
        Ok(Self { db })
    }

    pub fn list(&self) -> Result<Vec<CatalogGame>, CatalogError> {
        let mut stmt = self.db.prepare(
            "SELECT g.id, g.title, i.executable_path, g.steam_app_id
             FROM games g JOIN installations i ON i.game_id = g.id
             ORDER BY g.title COLLATE NOCASE, g.id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(CatalogGame {
                id: row.get(0)?,
                title: row.get(1)?,
                executable_path: row.get(2)?,
                steam_app_id: row.get(3)?,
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
        if self.db.execute("DELETE FROM games WHERE id = ?1", [id])? == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }
}
