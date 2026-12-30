fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "catalog_list",
            "catalog_create",
            "catalog_update",
            "catalog_delete",
            "catalog_link_groups",
            "catalog_unlink_identity",
            "catalog_relocate",
            "inventory_scan",
            "inventory_import",
            "launch_game",
        ]),
    ))
    .expect("failed to build the catalog permissions");
}
