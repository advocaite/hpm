use anyhow::Result;
use colored::Colorize;

pub fn run(query: &str) -> Result<()> {
    println!("{} \"{}\"...", "Searching".cyan().bold(), query);
    println!();
    println!(
        "{}",
        "Registry not yet configured. This feature requires a running hpm registry.".yellow()
    );
    Ok(())
}
