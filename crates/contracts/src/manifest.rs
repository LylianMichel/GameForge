use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fmt, str::FromStr};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestError {
    InvalidManifest,
    UnsupportedSchemaVersion,
    InvalidModuleId,
    InvalidVersion,
    UnknownCapability,
    DuplicateCapability,
}

impl ManifestError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidManifest => "invalid_manifest",
            Self::UnsupportedSchemaVersion => "unsupported_schema_version",
            Self::InvalidModuleId => "invalid_module_id",
            Self::InvalidVersion => "invalid_version",
            Self::UnknownCapability => "unknown_capability",
            Self::DuplicateCapability => "duplicate_capability",
        }
    }
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for ManifestError {}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct ModuleId(String);

impl FromStr for ModuleId {
    type Err = ManifestError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if !value.starts_with(|c: char| c.is_ascii_lowercase())
            || !value.split(['-', '.']).all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
        {
            return Err(ManifestError::InvalidModuleId);
        }
        Ok(Self(value.to_owned()))
    }
}

impl ModuleId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Version(String);

impl FromStr for Version {
    type Err = ManifestError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut parts = value.split('.');
        for _ in 0..3 {
            let part = parts.next().ok_or(ManifestError::InvalidVersion)?;
            if part.starts_with('+')
                || (part.starts_with('0') && part.len() > 1)
                || part.parse::<u32>().is_err()
            {
                return Err(ManifestError::InvalidVersion);
            }
        }
        if parts.next().is_some() {
            return Err(ManifestError::InvalidVersion);
        }
        Ok(Self(value.to_owned()))
    }
}

impl Version {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Capability {
    #[serde(rename = "catalog.read")]
    CatalogRead,
    #[serde(rename = "launch.request")]
    LaunchRequest,
    #[serde(rename = "storage.read")]
    StorageRead,
    #[serde(rename = "storage.write")]
    StorageWrite,
    #[serde(rename = "network.request")]
    NetworkRequest,
}

/// Les capacités sont des demandes. La validation du manifeste ne confère aucun droit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", try_from = "Value")]
pub struct ModuleManifest {
    schema_version: u32,
    pub id: ModuleId,
    pub version: Version,
    pub min_core_version: Version,
    capabilities: Vec<Capability>,
}

impl ModuleManifest {
    pub fn parse(json: &str) -> Result<Self, ManifestError> {
        let value: Value =
            serde_json::from_str(json).map_err(|_| ManifestError::InvalidManifest)?;
        value.try_into()
    }

    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    pub fn capabilities(&self) -> &[Capability] {
        &self.capabilities
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ManifestV1<'a> {
    schema_version: f64,
    id: &'a str,
    version: &'a str,
    min_core_version: &'a str,
    capabilities: Vec<&'a str>,
}

impl TryFrom<Value> for ModuleManifest {
    type Error = ManifestError;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        // Sélectionner le schéma avant de vérifier les champs propres à la v1.
        let schema = value
            .get("schemaVersion")
            .and_then(Value::as_f64)
            .filter(|n| n.fract() == 0.0 && (0.0..=u32::MAX as f64).contains(n))
            .ok_or(ManifestError::InvalidManifest)?;
        if schema != SCHEMA_VERSION as f64 {
            return Err(ManifestError::UnsupportedSchemaVersion);
        }

        let raw = ManifestV1::deserialize(&value).map_err(|_| ManifestError::InvalidManifest)?;
        let id = raw.id.parse()?;
        let version = raw.version.parse()?;
        let min_core_version = raw.min_core_version.parse()?;
        let mut capabilities = Vec::new();
        for name in raw.capabilities {
            let capability = Capability::deserialize(serde::de::value::StrDeserializer::<
                serde_json::Error,
            >::new(name))
            .map_err(|_| ManifestError::UnknownCapability)?;
            if capabilities.contains(&capability) {
                return Err(ManifestError::DuplicateCapability);
            }
            capabilities.push(capability);
        }
        Ok(Self {
            schema_version: raw.schema_version as u32,
            id,
            version,
            min_core_version,
            capabilities,
        })
    }
}
