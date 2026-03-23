use anyhow::{Context, Result};
use colored::Colorize;
use sha2::{Digest, Sha256};
use std::env;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;
use walkdir::WalkDir;

use crate::manifest::Manifest;

pub fn run() -> Result<()> {
    let cwd = env::current_dir()?;

    // Try loading manifest from project root or src/main/resources
    let manifest = if cwd.join("manifest.json").exists() {
        Manifest::load(&cwd)?
    } else if cwd.join("src/main/resources/manifest.json").exists() {
        Manifest::load_from(&cwd.join("src/main/resources/manifest.json"))?
    } else {
        anyhow::bail!("No manifest.json found. Run 'hpm init' first.");
    };

    let is_plugin = manifest.main.is_some();

    println!(
        "{} {} v{}...",
        "Packaging".cyan().bold(),
        manifest.name,
        manifest.version
    );

    let output_dir = cwd.join("dist");
    std::fs::create_dir_all(&output_dir)?;

    let filename = format!("{}-{}.hpm", manifest.name, manifest.version);
    let output_path = output_dir.join(&filename);

    if is_plugin {
        pack_plugin(&cwd, &output_path, &manifest)?;
    } else {
        pack_asset(&cwd, &output_path, &manifest)?;
    }

    let hash = hash_file(&output_path)?;

    println!();
    println!("{} {}", "done!".green().bold(), filename);
    println!("  Path: {}", output_path.display());
    println!("  SHA256: {}", hash);
    println!("  Size: {}", format_size(std::fs::metadata(&output_path)?.len()));

    Ok(())
}

fn pack_asset(project_dir: &Path, output: &Path, manifest: &Manifest) -> Result<()> {
    let file = File::create(output)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let manifest_json = serde_json::to_string_pretty(manifest)?;
    zip.start_file("manifest.json", options)?;
    zip.write_all(manifest_json.as_bytes())?;

    let server_dir = project_dir.join("Server");
    if server_dir.exists() {
        add_directory_to_zip(&mut zip, &server_dir, "Server", options)?;
    }

    let common_dir = project_dir.join("Common");
    if common_dir.exists() {
        add_directory_to_zip(&mut zip, &common_dir, "Common", options)?;
    }

    zip.finish()?;
    Ok(())
}

fn pack_plugin(project_dir: &Path, output: &Path, manifest: &Manifest) -> Result<()> {
    let file = File::create(output)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let manifest_json = serde_json::to_string_pretty(manifest)?;
    zip.start_file("manifest.json", options)?;
    zip.write_all(manifest_json.as_bytes())?;

    // Look for built JARs in common build output dirs
    let jar_dirs = ["build/libs", "target"];
    let mut found_jar = false;

    for jar_dir in &jar_dirs {
        let dir = project_dir.join(jar_dir);
        if dir.exists() {
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("jar") {
                    let name = path.file_name().unwrap().to_str().unwrap();
                    zip.start_file(format!("lib/{}", name), options)?;
                    let mut jar_file = File::open(&path)?;
                    let mut buf = Vec::new();
                    jar_file.read_to_end(&mut buf)?;
                    zip.write_all(&buf)?;
                    found_jar = true;
                    println!("  Added JAR: {}", name);
                }
            }
        }
    }

    if !found_jar {
        println!(
            "{}",
            "  warning: No JAR files found in build/libs or target/".yellow()
        );
        println!("  Run your build tool (gradle build / mvn package) first.");
    }

    zip.finish()?;
    Ok(())
}

fn add_directory_to_zip(
    zip: &mut ZipWriter<File>,
    dir: &Path,
    prefix: &str,
    options: SimpleFileOptions,
) -> Result<()> {
    for entry in WalkDir::new(dir) {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(dir)?;
        let archive_path = format!("{}/{}", prefix, relative.to_str().unwrap_or(""));

        if path.is_file() {
            zip.start_file(&archive_path, options)?;
            let mut f = File::open(path)?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf)?;
            zip.write_all(&buf)?;
        }
    }
    Ok(())
}

fn hash_file(path: &Path) -> Result<String> {
    let mut file = File::open(path).context("Could not open file for hashing")?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
