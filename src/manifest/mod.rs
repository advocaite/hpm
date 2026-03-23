use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use anyhow::{Context, Result};

pub const MANIFEST_FILE: &str = "manifest.json";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Author {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Email", default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "Url", default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Manifest {
    #[serde(rename = "Group")]
    pub group: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Version")]
    pub version: String,
    #[serde(rename = "Description")]
    pub description: String,
    #[serde(rename = "Authors")]
    pub authors: Vec<Author>,
    #[serde(rename = "Website", default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(rename = "Main", default, skip_serializing_if = "Option::is_none")]
    pub main: Option<String>,
    #[serde(rename = "ServerVersion")]
    pub server_version: String,
    #[serde(rename = "Dependencies", default)]
    pub dependencies: HashMap<String, String>,
    #[serde(rename = "OptionalDependencies", default)]
    pub optional_dependencies: HashMap<String, String>,
    #[serde(rename = "DisabledByDefault", default)]
    pub disabled_by_default: bool,
    #[serde(rename = "IncludesAssetPack", default, skip_serializing_if = "Option::is_none")]
    pub includes_asset_pack: Option<bool>,
    /// Local path dependencies (hpm-specific, not part of Hytale's manifest spec)
    #[serde(rename = "LocalDependencies", default, skip_serializing_if = "HashMap::is_empty")]
    pub local_dependencies: HashMap<String, String>,
    /// Catch-all for unknown Hytale-specific fields (HypertaleJavaAgent, Hyxin, etc.)
    /// so we don't silently drop them on round-trip
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModType {
    Asset,
    Plugin,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BuildSystem {
    Maven,
    Gradle,
}

impl std::fmt::Display for ModType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModType::Asset => write!(f, "asset"),
            ModType::Plugin => write!(f, "plugin"),
        }
    }
}

impl std::fmt::Display for BuildSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildSystem::Maven => write!(f, "maven"),
            BuildSystem::Gradle => write!(f, "gradle"),
        }
    }
}

impl Manifest {
    pub fn load(dir: &Path) -> Result<Self> {
        let path = dir.join(MANIFEST_FILE);
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        let manifest: Manifest = serde_json::from_str(&content)
            .with_context(|| format!("Invalid manifest in {}", path.display()))?;
        Ok(manifest)
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        let manifest: Manifest = serde_json::from_str(&content)
            .with_context(|| format!("Invalid manifest in {}", path.display()))?;
        Ok(manifest)
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        let path = dir.join(MANIFEST_FILE);
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}
