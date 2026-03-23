use crate::manifest::Manifest;
use anyhow::{Context, Result};
use semver::Version;
use std::path::Path;

pub struct LocalPathProvider;

impl LocalPathProvider {
    /// Load a manifest and parse its version from a local path.
    /// The path can be a directory containing manifest.json,
    /// a directory with src/main/resources/manifest.json (Gradle/Maven project),
    /// or a .hpm archive file.
    pub fn load_from_path(path: &Path) -> Result<(Manifest, Version)> {
        let manifest = if path.is_dir() {
            // Try root manifest.json first, then src/main/resources/manifest.json
            let root_manifest = path.join("manifest.json");
            let resources_manifest = path.join("src/main/resources/manifest.json");
            if root_manifest.exists() {
                Manifest::load(path)?
            } else if resources_manifest.exists() {
                Manifest::load_from(&resources_manifest)?
            } else {
                anyhow::bail!(
                    "No manifest.json found in '{}' or 'src/main/resources/'",
                    path.display()
                );
            }
        } else if path.extension().map_or(false, |e| e == "hpm") {
            Self::extract_manifest_from_hpm(path)?
        } else {
            anyhow::bail!(
                "Path '{}' is neither a directory nor a .hpm file",
                path.display()
            );
        };

        let version = Version::parse(&manifest.version)
            .with_context(|| {
                format!(
                    "Could not parse version '{}' for {}:{} — if this is a Gradle/Maven project, build it first so template variables are expanded",
                    manifest.version, manifest.group, manifest.name
                )
            })?;

        Ok((manifest, version))
    }

    fn extract_manifest_from_hpm(path: &Path) -> Result<Manifest> {
        let file = std::fs::File::open(path)?;
        let mut archive = zip::ZipArchive::new(file)?;
        let entry = archive
            .by_name("manifest.json")
            .with_context(|| format!("No manifest.json inside {}", path.display()))?;
        let manifest: Manifest = serde_json::from_reader(entry)?;
        Ok(manifest)
    }
}
