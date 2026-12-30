mod epic;
mod paths;
mod steam;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_MANIFESTS: usize = 4096;
const MAX_DIRECTORY_ENTRIES: usize = 8192;

struct Manifest {
    native_id: String,
    title: String,
    relative_dir: PathBuf,
    install_location: Option<PathBuf>,
}

use paths::valid_component;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Steam,
    Epic,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Complete,
    Partial,
    Unavailable,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    pub native_id: String,
    pub title: String,
    pub install_path: PathBuf,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryReport {
    pub games: Vec<DetectedGame>,
    pub status: Status,
    pub skipped_entries: usize,
}

impl InventoryReport {
    pub fn unavailable() -> Self {
        Self {
            games: Vec::new(),
            status: Status::Unavailable,
            skipped_entries: 0,
        }
    }

    fn skip(&mut self) {
        self.skipped_entries += 1;
        self.status = Status::Partial;
    }
}

pub fn scan(source: Source, manifest_root: &Path, install_root: Option<&Path>) -> InventoryReport {
    let root_name = match source {
        Source::Steam => "steamapps",
        Source::Epic => "Manifests",
    };
    if !manifest_root
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(root_name))
    {
        return InventoryReport::unavailable();
    }
    let resolved_root = match source {
        Source::Steam => None,
        Source::Epic => {
            let Some(chosen) = install_root.and_then(paths::stable_dir) else {
                return InventoryReport::unavailable();
            };
            Some(chosen)
        }
    };
    let Ok(_manifest_root_guard) = paths::guard_dir(manifest_root) else {
        return InventoryReport::unavailable();
    };
    let Ok(entries) = fs::read_dir(manifest_root) else {
        return InventoryReport::unavailable();
    };
    let mut report = InventoryReport {
        games: Vec::new(),
        status: Status::Complete,
        skipped_entries: 0,
    };
    let mut manifests = 0;
    for (index, entry) in entries.enumerate() {
        if index >= MAX_DIRECTORY_ENTRIES || manifests >= MAX_MANIFESTS {
            report.skip();
            break;
        }
        let Ok(entry) = entry else {
            report.skip();
            continue;
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let matches = match source {
            Source::Steam => name
                .strip_prefix("appmanifest_")
                .and_then(|name| name.strip_suffix(".acf"))
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())),
            Source::Epic => Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("item")),
        };
        if !matches {
            continue;
        }
        manifests += 1;
        match paths::read_manifest(manifest_root, name).and_then(|text| match source {
            Source::Steam => steam::parse(&text),
            Source::Epic => epic::parse(&text),
        }) {
            Ok(Some(manifest))
                if matches!(source, Source::Steam)
                    && name != format!("appmanifest_{}.acf", manifest.native_id) =>
            {
                report.skip()
            }
            // Steamworks Common Redistributables is shared client infrastructure.
            Ok(Some(manifest))
                if matches!(source, Source::Steam) && manifest.native_id == "228980" => {}
            Ok(Some(manifest)) => match detect(
                source,
                manifest_root,
                install_root.zip(resolved_root.as_deref()),
                manifest,
            ) {
                Some(game) => report.games.push(game),
                None => report.skip(),
            },
            Ok(None) => (),
            Err(()) => report.skip(),
        }
    }
    report.games.sort_by(|a, b| {
        (&a.native_id, &a.install_path, &a.title).cmp(&(&b.native_id, &b.install_path, &b.title))
    });
    report
        .games
        .dedup_by(|a, b| a.native_id == b.native_id && a.install_path == b.install_path);
    report.games.sort_by(|a, b| {
        (&a.title, &a.native_id, &a.install_path).cmp(&(&b.title, &b.native_id, &b.install_path))
    });
    report
}

fn detect(
    source: Source,
    manifest_root: &Path,
    install_roots: Option<(&Path, &Path)>,
    manifest: Manifest,
) -> Option<DetectedGame> {
    if manifest.title.len() > 1024
        || manifest.title.chars().any(char::is_control)
        || manifest.native_id.len() > 128
    {
        return None;
    }
    let install_path = match source {
        Source::Steam => manifest_root.join("common").join(manifest.relative_dir),
        Source::Epic => {
            let location = manifest.install_location?;
            let (chosen, resolved) = install_roots?;
            if !paths::within_chosen(&location, chosen, resolved) {
                return None;
            }
            location
        }
    };
    let install_path = paths::stable_dir(&install_path)?;
    if install_roots.is_some_and(|(_, resolved)| !paths::within(&install_path, resolved)) {
        return None;
    }
    Some(DetectedGame {
        install_path,
        native_id: manifest.native_id,
        title: manifest.title,
    })
}
