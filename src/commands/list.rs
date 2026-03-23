use anyhow::Result;
use colored::Colorize;
use std::env;

use crate::resolver::lockfile::Lockfile;
use crate::resolver::source::DependencySource;

pub fn run() -> Result<()> {
    let cwd = env::current_dir()?;

    match Lockfile::try_load(&cwd) {
        Some(lockfile) if !lockfile.packages.is_empty() => {
            println!("{}", "Installed packages:".cyan().bold());
            for (key, entry) in &lockfile.packages {
                let source_str = match &entry.source {
                    DependencySource::Path { path } => {
                        format!("path: {}", path.display())
                    }
                    DependencySource::Registry { url } => {
                        url.clone().unwrap_or_else(|| "registry".to_string())
                    }
                };
                println!("  {} v{} ({})", key, entry.version, source_str);
            }
        }
        _ => {
            println!("{}", "No packages installed.".yellow());
            println!("  Run {} to install dependencies.", "hpm install".yellow());
        }
    }
    Ok(())
}
