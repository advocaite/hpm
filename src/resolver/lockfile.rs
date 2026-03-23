use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use anyhow::{Context, Result};

use super::source::DependencySource;

pub const LOCKFILE_NAME: &str = "hpm-lock.json";

#[derive(Debug, Serialize, Deserialize)]
pub struct Lockfile {
    pub version: u32,
    pub packages: BTreeMap<String, LockEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LockEntry {
    pub version: String,
    pub source: DependencySource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
}

impl Lockfile {
    pub fn new() -> Self {
        Self {
            version: 1,
            packages: BTreeMap::new(),
        }
    }

    pub fn load(dir: &Path) -> Result<Self> {
        let path = dir.join(LOCKFILE_NAME);
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        let lockfile: Lockfile = serde_json::from_str(&content)
            .with_context(|| format!("Invalid lockfile at {}", path.display()))?;
        Ok(lockfile)
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        let path = dir.join(LOCKFILE_NAME);
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    pub fn try_load(dir: &Path) -> Option<Self> {
        Self::load(dir).ok()
    }
}
