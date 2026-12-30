use super::{read_game, CatalogError, CatalogGame, CatalogRepository, CatalogSource};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CatalogGroup {
    pub id: String,
    pub entries: Vec<CatalogGame>,
    pub title_collision: bool,
}

impl CatalogRepository {
    pub fn groups(&self) -> Result<Vec<CatalogGroup>, CatalogError> {
        let mut stmt = self.db.prepare(
            "SELECT e.id, e.title, e.executable_path, e.steam_app_id, e.install_path,
                    e.source, e.native_id, COALESCE(l.group_id, e.identity_key)
             FROM catalog_entries e
             LEFT JOIN catalog_identity_links l ON l.identity_key = e.identity_key
             ORDER BY e.title COLLATE NOCASE, e.id",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(7)?, read_game(row)?)))?;

        let mut grouped = HashMap::<String, Vec<CatalogGame>>::new();
        for row in rows {
            let (id, game) = row?;
            grouped.entry(id).or_default().push(game);
        }

        let mut groups: Vec<_> = grouped
            .into_iter()
            .map(|(id, mut entries)| {
                // Every valid Steam App ID can provide the official Steam cover URL.
                entries.sort_by_key(|entry| match (entry.source, entry.steam_app_id) {
                    (CatalogSource::Steam, Some(_)) => 0,
                    (CatalogSource::Manual, Some(_)) => 1,
                    _ => 2,
                });
                CatalogGroup {
                    id,
                    entries,
                    title_collision: false,
                }
            })
            .collect();
        groups.sort_by_cached_key(|group| {
            (
                group.entries[0].title.to_ascii_lowercase(),
                group.id.clone(),
            )
        });

        let mut owners = HashMap::new();
        for index in 0..groups.len() {
            let (earlier, remaining) = groups.split_at_mut(index);
            let group = &mut remaining[0];
            for entry in &group.entries {
                let title = entry
                    .title
                    .split_whitespace()
                    .map(str::to_lowercase)
                    .collect::<Vec<_>>()
                    .join(" ");
                let owner = *owners.entry(title).or_insert(index);
                if owner != index {
                    earlier[owner].title_collision = true;
                    group.title_collision = true;
                }
            }
        }
        Ok(groups)
    }

    pub fn link_groups(&mut self, keep_id: &str, other_id: &str) -> Result<(), CatalogError> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let keep = group_identities(&tx, keep_id)?;
        let other = group_identities(&tx, other_id)?;
        if keep_id == other_id {
            return Err(CatalogError::IdentityConflict);
        }

        let group_id = if keep.len() > 1 {
            keep_id.to_owned()
        } else {
            format!("linked:{}", Uuid::new_v4())
        };
        {
            let mut link = tx.prepare(
                "INSERT INTO catalog_identity_links (identity_key, group_id) VALUES (?1, ?2)
                 ON CONFLICT(identity_key) DO UPDATE SET group_id = excluded.group_id",
            )?;
            for identity in keep.iter().chain(&other) {
                link.execute(params![identity, group_id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn unlink_identity(&mut self, entry_id: &str) -> Result<(), CatalogError> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let identity = entry_identity(&tx, entry_id)?.ok_or(CatalogError::NotFound)?;
        let group_id: String = tx
            .query_row(
                "DELETE FROM catalog_identity_links WHERE identity_key = ?1 RETURNING group_id",
                [&identity],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(CatalogError::IdentityConflict)?;
        dissolve_singleton(&tx, &group_id)?;
        tx.commit()?;
        Ok(())
    }

    pub fn relocate(&mut self, old_id: &str, new_id: &str) -> Result<(), CatalogError> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let find = |id| {
            tx.query_row(
                "SELECT identity_key, install_path FROM catalog_entries WHERE id = ?1",
                [id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
            )
            .optional()?
            .ok_or(CatalogError::NotFound)
        };
        let (old_identity, old_path) = find(old_id)?;
        let (new_identity, new_path) = find(new_id)?;
        let (Some(old_path), Some(new_path)) = (old_path, new_path) else {
            return Err(CatalogError::IdentityConflict);
        };
        if old_identity != new_identity || old_id == new_id || old_path == new_path {
            return Err(CatalogError::IdentityConflict);
        }

        // A v2 catalog could contain multiple Steam ID spellings at one path.
        // Consolidate aliases at the selected paths while retaining the old row ID.
        tx.execute(
            "DELETE FROM imported_games WHERE id IN (
                 SELECT id FROM catalog_entries
                 WHERE identity_key = ?1 AND install_path IN (?2, ?3) AND id != ?4
             )",
            params![old_identity, old_path, new_path, old_id],
        )?;
        tx.execute(
            "UPDATE imported_games SET install_path = ?2 WHERE id = ?1",
            params![old_id, new_path],
        )?;
        tx.commit()?;
        Ok(())
    }
}

fn group_identities(db: &Connection, group_id: &str) -> Result<Vec<String>, CatalogError> {
    let mut stmt = db.prepare(
        "SELECT DISTINCT e.identity_key FROM catalog_entries e
         LEFT JOIN catalog_identity_links l ON l.identity_key = e.identity_key
         WHERE COALESCE(l.group_id, e.identity_key) = ?1",
    )?;
    let rows = stmt.query_map([group_id], |row| row.get(0))?;
    let identities = rows.collect::<Result<Vec<_>, _>>()?;
    if identities.is_empty() {
        return Err(CatalogError::NotFound);
    }
    Ok(identities)
}

pub(super) fn entry_identity(db: &Connection, id: &str) -> rusqlite::Result<Option<String>> {
    db.query_row(
        "SELECT identity_key FROM catalog_entries WHERE id = ?1",
        [id],
        |row| row.get(0),
    )
    .optional()
}

pub(super) fn prune_unused_link(db: &Connection, identity: &str) -> rusqlite::Result<()> {
    let group_id: Option<String> = db
        .query_row(
            "DELETE FROM catalog_identity_links WHERE identity_key = ?1
             AND NOT EXISTS(SELECT 1 FROM catalog_entries WHERE identity_key = ?1)
             RETURNING group_id",
            [identity],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(group_id) = group_id {
        dissolve_singleton(db, &group_id)?;
    }
    Ok(())
}

fn dissolve_singleton(db: &Connection, group_id: &str) -> rusqlite::Result<()> {
    db.execute(
        "DELETE FROM catalog_identity_links WHERE group_id = ?1
         AND (SELECT COUNT(*) FROM catalog_identity_links WHERE group_id = ?1) = 1",
        [group_id],
    )?;
    Ok(())
}
