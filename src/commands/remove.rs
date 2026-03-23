use anyhow::{Context, Result};
use colored::Colorize;
use std::env;

use crate::manifest::Manifest;
use crate::resolver::lockfile::Lockfile;
use crate::resolver::PackageId;

pub fn run(name: &str) -> Result<()> {
    let cwd = env::current_dir()?;

    let (mut manifest, manifest_dir) = if cwd.join("manifest.json").exists() {
        (Manifest::load(&cwd)?, cwd.clone())
    } else if cwd.join("src/main/resources/manifest.json").exists() {
        let p = cwd.join("src/main/resources");
        (Manifest::load(&p)?, p)
    } else {
        anyhow::bail!("No manifest.json found. Run 'hpm init' first.");
    };

    let pkg_id = PackageId::parse(name)
        .with_context(|| "Package name must be in 'Group:Name' format")?;
    let key = pkg_id.to_key();

    let removed_dep = manifest.dependencies.remove(&key).is_some();
    let removed_local = manifest.local_dependencies.remove(&key).is_some();

    if !removed_dep && !removed_local {
        println!("{} {} is not a dependency.", "warning:".yellow().bold(), key);
        return Ok(());
    }

    manifest.save(&manifest_dir)?;

    // Remove from lockfile if it exists
    if let Some(mut lockfile) = Lockfile::try_load(&cwd) {
        lockfile.packages.remove(&key);
        lockfile.save(&cwd)?;
    }

    // Remove from hpm_modules/
    let modules_dir = cwd.join("hpm_modules").join(pkg_id.to_dir_name());
    if modules_dir.exists() {
        std::fs::remove_dir_all(&modules_dir)?;
    }

    println!("{} Removed {}", "done!".green().bold(), key);
    Ok(())
}
