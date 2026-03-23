use anyhow::Result;
use colored::Colorize;
use std::env;

use crate::manifest::{Manifest, MANIFEST_FILE};

pub fn run(name: &str) -> Result<()> {
    let cwd = env::current_dir()?;

    // Check project root
    let manifest = if cwd.join(MANIFEST_FILE).exists() {
        Some(Manifest::load(&cwd)?)
    } else if cwd.join("src/main/resources").join(MANIFEST_FILE).exists() {
        Some(Manifest::load_from(&cwd.join("src/main/resources").join(MANIFEST_FILE))?)
    } else {
        None
    };

    if let Some(m) = manifest {
        if m.name.eq_ignore_ascii_case(name) {
            print_manifest_info(&m);
            return Ok(());
        }
    }

    println!(
        "{}",
        "Registry not yet configured. Cannot look up remote mod info.".yellow()
    );
    Ok(())
}

fn print_manifest_info(m: &Manifest) {
    println!("{} v{}", m.name.bold(), m.version);
    println!("  {}", m.description);
    println!();
    println!("  Group:          {}", m.group);
    if let Some(ref main) = m.main {
        println!("  Main:           {}", main);
    }
    println!("  ServerVersion:  {}", m.server_version);
    if !m.authors.is_empty() {
        let names: Vec<&str> = m.authors.iter().map(|a| a.name.as_str()).collect();
        println!("  Authors:        {}", names.join(", "));
    }
    if let Some(ref website) = m.website {
        println!("  Website:        {}", website);
    }
    if !m.dependencies.is_empty() {
        println!("  Dependencies:");
        for (dep, ver) in &m.dependencies {
            println!("    {} @ {}", dep, ver);
        }
    }
}
