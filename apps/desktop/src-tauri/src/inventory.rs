use crate::catalog::with_catalog;
use gameforge_adapters_platform::{scan, InventoryReport, Source};
use gameforge_core::{CatalogSource, ImportResult, ImportedGame};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[derive(Default)]
pub struct InventorySession(Mutex<[Option<Snapshot>; 2]>);

struct Snapshot {
    id: String,
    games: Option<Arc<Vec<ImportedGame>>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanPreview {
    #[serde(flatten)]
    report: InventoryReport,
    report_id: Option<String>,
}

fn slot(source: Source) -> usize {
    match source {
        Source::Steam => 0,
        Source::Epic => 1,
    }
}

#[tauri::command]
pub async fn inventory_scan(
    app: AppHandle,
    source: Source,
    manifest_root: String,
    install_root: Option<String>,
) -> ScanPreview {
    let session = app.state::<InventorySession>();
    let id = Uuid::new_v4().to_string();
    if let Ok(mut slots) = session.0.lock() {
        slots[slot(source)] = Some(Snapshot {
            id: id.clone(),
            games: None,
        });
    } else {
        return ScanPreview {
            report: InventoryReport::unavailable(),
            report_id: None,
        };
    }

    let report = tauri::async_runtime::spawn_blocking(move || {
        let install_root = install_root.map(PathBuf::from);
        scan(source, Path::new(&manifest_root), install_root.as_deref())
    })
    .await
    .unwrap_or_else(|_| InventoryReport::unavailable());

    let mut report_id = None;
    if !report.games.is_empty() {
        if let Ok(mut slots) = session.0.lock() {
            if let Some(snapshot) = slots[slot(source)]
                .as_mut()
                .filter(|snapshot| snapshot.id == id)
            {
                let games = report
                    .games
                    .iter()
                    .map(|game| ImportedGame {
                        native_id: game.native_id.clone(),
                        title: game.title.clone(),
                        install_path: game.install_path.to_string_lossy().into_owned(),
                    })
                    .collect();
                snapshot.games = Some(Arc::new(games));
                report_id = Some(id);
            }
        }
    }
    ScanPreview { report, report_id }
}

#[tauri::command]
pub async fn inventory_import(
    app: AppHandle,
    source: Source,
    report_id: String,
) -> Result<ImportResult, &'static str> {
    let games = app
        .state::<InventorySession>()
        .0
        .lock()
        .map_err(|_| "storage_error")?[slot(source)]
    .as_ref()
    .filter(|snapshot| snapshot.id == report_id)
    .and_then(|snapshot| snapshot.games.clone())
    .ok_or("inventory_stale")?;
    let source = match source {
        Source::Steam => CatalogSource::Steam,
        Source::Epic => CatalogSource::Epic,
    };
    with_catalog(app, move |catalog| catalog.import(source, &games)).await
}
