use crate::catalog::with_catalog;
use gameforge_core::{CatalogGame, CatalogSource};
use gameforge_launch::{launch, LaunchError, LaunchMethod, LaunchRequest};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{async_runtime::spawn_blocking, AppHandle};

static LAUNCH_ACTIVE: AtomicBool = AtomicBool::new(false);

struct ActiveLaunch;

impl Drop for ActiveLaunch {
    fn drop(&mut self) {
        LAUNCH_ACTIVE.store(false, Ordering::Release);
    }
}

#[tauri::command]
pub async fn launch_game(app: AppHandle, entry_id: String) -> Result<LaunchMethod, &'static str> {
    let entry = with_catalog(app, move |catalog| catalog.get(&entry_id)).await?;
    spawn_blocking(move || {
        let request = request(&entry)?;
        if LAUNCH_ACTIVE.swap(true, Ordering::AcqRel) {
            return Err("launch_busy");
        }
        let _active = ActiveLaunch;
        launch(request).map_err(|error| error.code())
    })
    .await
    .map_err(|_| LaunchError::DispatchFailed.code())?
}

fn request(entry: &CatalogGame) -> Result<LaunchRequest<'_>, &'static str> {
    let invalid = LaunchError::InvalidTarget.code();
    let not_installed = LaunchError::NotInstalled.code();
    let install_dir = || {
        entry
            .install_path
            .as_deref()
            .map(Path::new)
            .ok_or(not_installed)
    };
    match entry.source {
        CatalogSource::Steam => Ok(LaunchRequest::Steam {
            app_id: entry.steam_app_id.ok_or(invalid)?,
            install_dir: install_dir()?,
        }),
        CatalogSource::Epic => Ok(LaunchRequest::Epic {
            native_id: entry.native_id.as_deref().ok_or(invalid)?,
            install_dir: install_dir()?,
        }),
        CatalogSource::Manual => Ok(LaunchRequest::Manual {
            executable: entry
                .executable_path
                .as_deref()
                .map(Path::new)
                .ok_or(not_installed)?,
        }),
    }
}
