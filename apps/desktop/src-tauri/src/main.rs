#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            catalog::catalog_list,
            catalog::catalog_create,
            catalog::catalog_update,
            catalog::catalog_delete
        ])
        .run(tauri::generate_context!())
        .expect("failed to run GameForge Ultimate");
}
