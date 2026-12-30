#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod inventory;
mod launch;

fn main() {
    tauri::Builder::default()
        .manage(inventory::InventorySession::default())
        .invoke_handler(tauri::generate_handler![
            catalog::catalog_list,
            catalog::catalog_create,
            catalog::catalog_update,
            catalog::catalog_delete,
            catalog::catalog_link_groups,
            catalog::catalog_unlink_identity,
            catalog::catalog_relocate,
            inventory::inventory_scan,
            inventory::inventory_import,
            launch::launch_game
        ])
        .run(tauri::generate_context!())
        .expect("failed to run GameForge Ultimate");
}
