mod commands;
mod manifest;
mod registry;
mod resolver;

use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(name = "hpm")]
#[command(about = "Hytale Package Manager — manage mods, asset packs, and dependencies")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new Hytale mod project
    Init {
        /// Directory name to create (defaults to current directory)
        path: Option<String>,
    },
    /// Package a mod for distribution
    Pack,
    /// Install dependencies (or a specific package)
    Install {
        /// Specific package to install (Group:Name). Omit to install all.
        name: Option<String>,
        /// Version constraint
        #[arg(long)]
        version: Option<String>,
        /// Local path to the package
        #[arg(long)]
        path: Option<String>,
    },
    /// Add a dependency to the current project
    Add {
        /// Package to add (Group:Name)
        name: String,
        /// Version constraint (default: "*")
        #[arg(long)]
        version: Option<String>,
        /// Local filesystem path to the package
        #[arg(long)]
        path: Option<String>,
    },
    /// Remove a dependency from the current project
    Remove {
        /// Package to remove (Group:Name)
        name: String,
    },
    /// Search for mods in the registry
    Search {
        /// Search query
        query: String,
    },
    /// Publish a mod to the registry
    Publish,
    /// List installed mods
    List,
    /// Show info about a mod
    Info {
        /// Name of the mod
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { path } => commands::init::run(path.as_deref()),
        Commands::Pack => commands::pack::run(),
        Commands::Install {
            name,
            version,
            path,
        } => commands::install::run(name.as_deref(), version.as_deref(), path.as_deref()),
        Commands::Add {
            name,
            version,
            path,
        } => commands::add::run(&name, version.as_deref(), path.as_deref()),
        Commands::Remove { name } => commands::remove::run(&name),
        Commands::Search { query } => commands::search::run(&query),
        Commands::Publish => commands::publish::run(),
        Commands::List => commands::list::run(),
        Commands::Info { name } => commands::info::run(&name),
    };

    if let Err(e) = result {
        eprintln!("{} {}", "error:".red().bold(), e);
        std::process::exit(1);
    }
}
