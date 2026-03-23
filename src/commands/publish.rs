use anyhow::Result;
use colored::Colorize;

pub fn run() -> Result<()> {
    println!("{}", "Publishing...".cyan().bold());
    println!();
    println!(
        "{}",
        "Registry not yet configured. This feature requires a running hpm registry.".yellow()
    );
    println!("  Set your registry with: hpm config registry <url>");
    Ok(())
}
