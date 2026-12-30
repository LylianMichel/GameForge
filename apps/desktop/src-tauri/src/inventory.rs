use gameforge_adapters_platform::{scan, InventoryReport, Source};
use std::path::{Path, PathBuf};

#[tauri::command]
pub async fn inventory_scan(
    source: Source,
    manifest_root: String,
    install_root: Option<String>,
) -> InventoryReport {
    tauri::async_runtime::spawn_blocking(move || {
        let install_root = install_root.map(PathBuf::from);
        scan(source, Path::new(&manifest_root), install_root.as_deref())
    })
    .await
    .unwrap_or_else(|_| InventoryReport::unavailable())
}
