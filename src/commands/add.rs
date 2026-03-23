use anyhow::{Context, Result};
use colored::Colorize;
use std::env;

use crate::manifest::Manifest;
use crate::resolver::PackageId;

pub fn run(name: &str, version: Option<&str>, path: Option<&str>) -> Result<()> {
    let cwd = env::current_dir()?;

    // Find and load the manifest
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

    let version_constraint = version.unwrap_or("*").to_string();
    manifest
        .dependencies
        .insert(key.clone(), version_constraint.clone());

    if let Some(local_path) = path {
        manifest
            .local_dependencies
            .insert(key.clone(), local_path.to_string());
        manifest.save(&manifest_dir)?;
        println!(
            "{} Added {} @ {} (path: {})",
            "done!".green().bold(),
            key,
            version_constraint,
            local_path
        );
    } else {
        manifest.save(&manifest_dir)?;
        println!(
            "{} Added {} @ {}",
            "done!".green().bold(),
            key,
            version_constraint
        );
    }

    println!("  Run {} to install.", "hpm install".yellow());
    Ok(())
}
