use anyhow::{Context, Result};
use colored::Colorize;
use std::env;
use std::path::Path;
use walkdir::WalkDir;

use crate::manifest::Manifest;
use crate::resolver::lockfile::LOCKFILE_NAME;
use crate::resolver::source::DependencySource;
use crate::resolver::{PackageId, Resolver};

pub fn run(name: Option<&str>, _version: Option<&str>, path: Option<&str>) -> Result<()> {
    let cwd = env::current_dir()?;

    let manifest = if cwd.join("manifest.json").exists() {
        Manifest::load(&cwd)?
    } else if cwd.join("src/main/resources/manifest.json").exists() {
        Manifest::load_from(&cwd.join("src/main/resources/manifest.json"))?
    } else {
        anyhow::bail!("No manifest.json found. Run 'hpm init' first.");
    };

    if name.is_some() && path.is_some() {
        println!(
            "  Use {} to add dependencies to your manifest first.",
            "hpm add".yellow()
        );
    }

    install_all(&cwd, &manifest)
}

fn install_all(project_dir: &Path, manifest: &Manifest) -> Result<()> {
    if manifest.dependencies.is_empty() && manifest.local_dependencies.is_empty() {
        println!("  No dependencies to install.");
        return Ok(());
    }

    println!("{}", "Resolving dependencies...".cyan().bold());

    let resolver = Resolver::new(project_dir.to_path_buf());
    let lockfile = resolver.resolve(manifest)?;

    if lockfile.packages.is_empty() {
        println!("  No dependencies to install.");
        return Ok(());
    }

    lockfile.save(project_dir)?;
    println!("  {} {}", "wrote".green(), LOCKFILE_NAME);

    let modules_dir = project_dir.join("hpm_modules");
    std::fs::create_dir_all(&modules_dir)?;

    for (key, entry) in &lockfile.packages {
        let pkg_id = PackageId::parse(key)?;
        let dest = modules_dir.join(pkg_id.to_dir_name());

        match &entry.source {
            DependencySource::Path { path } => {
                if dest.exists() {
                    std::fs::remove_dir_all(&dest)?;
                }
                copy_dir_recursive(path, &dest)?;
                println!(
                    "  {} {} v{} (local: {})",
                    "+".green(),
                    key,
                    entry.version,
                    path.display()
                );
            }
            DependencySource::Registry { .. } => {
                println!(
                    "  {} {} v{} (registry not yet supported)",
                    "?".yellow(),
                    key,
                    entry.version
                );
            }
        }
    }

    println!();
    println!(
        "{} Installed {} package(s)",
        "done!".green().bold(),
        lockfile.packages.len()
    );
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in WalkDir::new(src).min_depth(1) {
        let entry = entry?;
        let relative = entry.path().strip_prefix(src)?;
        let target = dst.join(relative);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(entry.path(), &target)
                .with_context(|| format!("Failed to copy {}", entry.path().display()))?;
        }
    }
    Ok(())
}
