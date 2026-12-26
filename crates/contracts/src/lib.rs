//! Contrats de données partagés avec le frontend, indépendants du runtime Tauri.

mod ids;
mod manifest;

pub use ids::{GameId, InstallationId};
pub use manifest::{Capability, ManifestError, ModuleId, ModuleManifest, Version, SCHEMA_VERSION};
