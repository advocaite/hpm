# hpm — Hytale Package Manager

A package manager for the Hytale modding ecosystem. Manage plugins, asset packs, and their dependencies from the command line.

![hpm CLI](CLI.png)

## Features

- **Project scaffolding** — `hpm init` creates a new mod project with the correct manifest format, build files (Maven or Gradle), and a starter plugin class
- **Dependency management** — declare dependencies in your `manifest.json`, resolve them with `hpm install`, and lock versions with `hpm-lock.json`
- **Packaging** — `hpm pack` bundles your mod into a distributable `.hpm` archive with SHA-256 checksums
- **Cross-platform** — single binary for Windows, macOS, and Linux

## Supported Mod Formats

- **Plugins** — Java/Kotlin JARs built with Maven or Gradle
- **Asset Packs** — zip archives containing `Server/` and `Common/` directories with a `manifest.json`

## Installation

Requires [Rust](https://rustup.rs/) to build from source:

```bash
git clone https://github.com/advocaite/hpm.git
cd hpm
cargo build --release
```

The binary will be at `target/release/hpm` (or `hpm.exe` on Windows).

## Quick Start

```bash
# Create a new plugin project
hpm init my-plugin
cd my-plugin

# Add a local dependency
hpm add Hypertale:Hypertale --path ../path/to/hypertale

# Resolve and install dependencies
hpm install

# Build your plugin (gradle or maven), then package it
gradle build
hpm pack

# List installed dependencies
hpm list
```

## Commands

| Command | Description |
|---------|-------------|
| `hpm init [path]` | Create a new mod project (plugin or asset pack) |
| `hpm add <Group:Name> [--version constraint] [--path local/path]` | Add a dependency |
| `hpm remove <Group:Name>` | Remove a dependency |
| `hpm install` | Resolve and install all dependencies |
| `hpm pack` | Package the mod for distribution |
| `hpm list` | Show installed packages |
| `hpm info <name>` | Show mod details |
| `hpm search <query>` | Search the registry (coming soon) |
| `hpm publish` | Publish to the registry (coming soon) |

## Manifest Format

hpm uses Hytale's native `manifest.json` format:

```json
{
  "Group": "com.example",
  "Name": "MyPlugin",
  "Version": "1.0.0",
  "Description": "My awesome Hytale plugin",
  "Authors": [{ "Name": "YourName" }],
  "Main": "com.example.myplugin.MyPlugin",
  "ServerVersion": "*",
  "Dependencies": {
    "Hypertale:Hypertale": "*"
  },
  "OptionalDependencies": {},
  "DisabledByDefault": false
}
```

For local development dependencies, hpm adds a `LocalDependencies` field:

```json
{
  "LocalDependencies": {
    "Hypertale:Hypertale": "../path/to/hypertale"
  }
}
```

## Lockfile

`hpm install` generates an `hpm-lock.json` that pins exact versions for reproducible builds:

```json
{
  "version": 1,
  "packages": {
    "Hypertale:Hypertale": {
      "version": "1.3.1",
      "source": { "type": "path", "path": "../Hypertale" },
      "dependencies": []
    }
  }
}
```

## Roadmap

- [ ] Package registry (publish, search, install from remote)
- [ ] Global cache (`~/.hpm/cache/`) to avoid re-downloading
- [ ] `hpm deploy` — copy resolved mods directly to `Server/mods/`
- [ ] `hpm update` — update deps to newest compatible versions
- [ ] `hpm validate` — check manifest and JAR structure before publishing

## License

MIT
