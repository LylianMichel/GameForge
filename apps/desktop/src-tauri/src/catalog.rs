use gameforge_core::{CatalogError, CatalogGame, CatalogGroup, CatalogInput, CatalogRepository};
use tauri::{async_runtime::spawn_blocking, AppHandle, Manager};

pub(crate) async fn with_catalog<T: Send + 'static>(
    app: AppHandle,
    operation: impl FnOnce(&mut CatalogRepository) -> Result<T, CatalogError> + Send + 'static,
) -> Result<T, &'static str> {
    let path = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "storage_error")?;
    spawn_blocking(move || {
        std::fs::create_dir_all(&path).map_err(|_| "storage_error")?;
        let mut catalog =
            CatalogRepository::open(&path.join("catalog.sqlite3")).map_err(|error| error.code())?;
        operation(&mut catalog).map_err(|error| error.code())
    })
    .await
    .map_err(|_| "storage_error")?
}

#[tauri::command]
pub async fn catalog_list(app: AppHandle) -> Result<Vec<CatalogGroup>, &'static str> {
    with_catalog(app, |catalog| catalog.groups()).await
}

#[tauri::command]
pub async fn catalog_create(
    app: AppHandle,
    input: CatalogInput,
) -> Result<CatalogGame, &'static str> {
    with_catalog(app, move |catalog| catalog.create(input)).await
}

#[tauri::command]
pub async fn catalog_update(
    app: AppHandle,
    id: String,
    input: CatalogInput,
) -> Result<CatalogGame, &'static str> {
    with_catalog(app, move |catalog| catalog.update(&id, input)).await
}

#[tauri::command]
pub async fn catalog_delete(app: AppHandle, id: String) -> Result<(), &'static str> {
    with_catalog(app, move |catalog| catalog.delete(&id)).await
}

#[tauri::command]
pub async fn catalog_link_groups(
    app: AppHandle,
    keep_id: String,
    other_id: String,
) -> Result<(), &'static str> {
    with_catalog(app, move |catalog| catalog.link_groups(&keep_id, &other_id)).await
}

#[tauri::command]
pub async fn catalog_unlink_identity(app: AppHandle, entry_id: String) -> Result<(), &'static str> {
    with_catalog(app, move |catalog| catalog.unlink_identity(&entry_id)).await
}

#[tauri::command]
pub async fn catalog_relocate(
    app: AppHandle,
    old_id: String,
    new_id: String,
) -> Result<(), &'static str> {
    with_catalog(app, move |catalog| catalog.relocate(&old_id, &new_id)).await
}
