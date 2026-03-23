use anyhow::{bail, Result};
use colored::Colorize;
use dialoguer::{Input, Select};
use std::env;
use std::path::{Path, PathBuf};

use crate::manifest::{Author, BuildSystem, Manifest, ModType, MANIFEST_FILE};

pub fn run(path: Option<&str>) -> Result<()> {
    let target_dir = match path {
        Some(p) => {
            let dir = PathBuf::from(p);
            if !dir.exists() {
                std::fs::create_dir_all(&dir)?;
            }
            dir.canonicalize()?
        }
        None => env::current_dir()?,
    };

    if target_dir.join(MANIFEST_FILE).exists() {
        bail!("A {} already exists in {}", MANIFEST_FILE, target_dir.display());
    }

    println!("{}", "Initializing a new Hytale mod project...".cyan().bold());
    println!("  Location: {}", target_dir.display());
    println!();

    let default_name = target_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("MyMod")
        .to_string();

    let name: String = Input::new()
        .with_prompt("Mod name")
        .default(default_name)
        .interact_text()?;

    let group: String = Input::new()
        .with_prompt("Group (e.g. com.yourname)")
        .default("com.example".to_string())
        .interact_text()?;

    let description: String = Input::new()
        .with_prompt("Description")
        .default(String::new())
        .interact_text()?;

    let author_name: String = Input::new()
        .with_prompt("Author name")
        .default(String::new())
        .interact_text()?;

    let mod_type_options = &["Plugin (Java/Kotlin JAR)", "Asset Pack (zip)"];
    let mod_type_idx = Select::new()
        .with_prompt("Mod type")
        .items(mod_type_options)
        .default(0)
        .interact()?;

    let mod_type = match mod_type_idx {
        0 => ModType::Plugin,
        _ => ModType::Asset,
    };

    let build_system = if mod_type == ModType::Plugin {
        let build_options = &["Gradle (recommended)", "Maven"];
        let build_idx = Select::new()
            .with_prompt("Build system")
            .items(build_options)
            .default(0)
            .interact()?;
        match build_idx {
            0 => Some(BuildSystem::Gradle),
            _ => Some(BuildSystem::Maven),
        }
    } else {
        None
    };

    let main_class = if mod_type == ModType::Plugin {
        let package_name = format!("{}.{}", group, name.to_lowercase().replace('-', "_"));
        let class_name = to_pascal_case(&name);
        Some(format!("{}.{}", package_name, class_name))
    } else {
        None
    };

    let authors = if author_name.is_empty() {
        vec![]
    } else {
        vec![Author {
            name: author_name,
            email: None,
            url: None,
        }]
    };

    let manifest = Manifest {
        group: group.clone(),
        name: name.clone(),
        version: "1.0.0".to_string(),
        description,
        authors,
        website: None,
        main: main_class.clone(),
        server_version: "*".to_string(),
        dependencies: Default::default(),
        optional_dependencies: Default::default(),
        disabled_by_default: false,
        includes_asset_pack: if mod_type == ModType::Asset { Some(true) } else { None },
        local_dependencies: Default::default(),
        extra: Default::default(),
    };

    match &mod_type {
        ModType::Asset => {
            create_asset_project(&target_dir, &manifest)?;
        }
        ModType::Plugin => {
            let bs = build_system.as_ref().unwrap();
            create_plugin_project(&target_dir, &manifest, bs)?;
        }
    }

    println!();
    println!("{} Created {} ({} mod)", "done!".green().bold(), name, mod_type);
    println!("  Location: {}", target_dir.display());
    println!();
    println!("Next steps:");
    if let Some(ref bs) = build_system {
        match bs {
            BuildSystem::Gradle => {
                println!("  {} — build your plugin", "gradle build".yellow());
                println!("  {} — package for distribution", "hpm pack".yellow());
            }
            BuildSystem::Maven => {
                println!("  {} — build your plugin", "mvn clean package".yellow());
                println!("  {} — package for distribution", "hpm pack".yellow());
            }
        }
    } else {
        println!("  Put your assets in the {} and {} folders", "Server/".yellow(), "Common/".yellow());
        println!("  {} — package for distribution", "hpm pack".yellow());
    }

    Ok(())
}

fn create_asset_project(dir: &Path, manifest: &Manifest) -> Result<()> {
    manifest.save(dir)?;
    std::fs::create_dir_all(dir.join("Server"))?;
    std::fs::create_dir_all(dir.join("Common"))?;
    Ok(())
}

fn create_plugin_project(dir: &Path, manifest: &Manifest, build_system: &BuildSystem) -> Result<()> {
    let main_class = manifest.main.as_ref().unwrap();
    let class_name = main_class.rsplit('.').next().unwrap();
    let package_path = main_class
        .rsplit_once('.')
        .map(|(pkg, _)| pkg.replace('.', "/"))
        .unwrap_or_default();

    // Create source directories
    let src_dir = dir.join("src").join("main").join("java").join(&package_path);
    std::fs::create_dir_all(&src_dir)?;

    let resources_dir = dir.join("src").join("main").join("resources");
    std::fs::create_dir_all(&resources_dir)?;

    // Write manifest.json into resources (goes inside the JAR)
    manifest.save_to(&resources_dir.join(MANIFEST_FILE))?;

    // Generate main plugin class
    let package_name = main_class.rsplit_once('.').map(|(pkg, _)| pkg).unwrap_or("");
    let plugin_java = generate_plugin_class(package_name, class_name);
    std::fs::write(src_dir.join(format!("{}.java", class_name)), plugin_java)?;

    // Generate build files
    match build_system {
        BuildSystem::Maven => {
            let pom = generate_pom_xml(&manifest.group, &manifest.name, &manifest.version);
            std::fs::write(dir.join("pom.xml"), pom)?;
        }
        BuildSystem::Gradle => {
            let build_gradle = generate_build_gradle(&manifest.group, &manifest.name, &manifest.version);
            std::fs::write(dir.join("build.gradle"), build_gradle)?;

            let settings_gradle = generate_settings_gradle(&manifest.name);
            std::fs::write(dir.join("settings.gradle"), settings_gradle)?;

            let gradle_props = generate_gradle_properties();
            std::fs::write(dir.join("gradle.properties"), gradle_props)?;
        }
    }

    Ok(())
}

fn generate_plugin_class(package_name: &str, class_name: &str) -> String {
    format!(
        r#"package {package_name};

import com.hypixel.hytale.server.core.plugin.JavaPlugin;
import com.hypixel.hytale.server.core.plugin.JavaPluginInit;

public final class {class_name} extends JavaPlugin {{

    public {class_name}(JavaPluginInit init) {{
        super(init);
    }}

    @Override
    protected void setup() {{
        this.getLogger().atInfo().log("{class_name} setup complete!");
    }}

    @Override
    protected void start() {{
        this.getLogger().atInfo().log("{class_name} started!");
    }}

    @Override
    protected void shutdown() {{
        this.getLogger().atInfo().log("{class_name} shutting down!");
    }}
}}
"#
    )
}

fn generate_pom_xml(group: &str, name: &str, version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 http://maven.apache.org/xsd/maven-4.0.0.xsd">
    <modelVersion>4.0.0</modelVersion>

    <groupId>{group}</groupId>
    <artifactId>{name}</artifactId>
    <version>{version}</version>

    <properties>
        <maven.compiler.source>25</maven.compiler.source>
        <maven.compiler.target>25</maven.compiler.target>
        <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
    </properties>

    <dependencies>
        <dependency>
            <groupId>com.hypixel.hytale</groupId>
            <artifactId>HytaleServer</artifactId>
            <version>1.0-SNAPSHOT</version>
            <scope>system</scope>
            <systemPath>${{project.basedir}}/libs/HytaleServer.jar</systemPath>
        </dependency>
    </dependencies>

</project>
"#
    )
}

fn generate_build_gradle(group: &str, _name: &str, version: &str) -> String {
    format!(
        r#"plugins {{
    id 'java'
}}

ext {{
    userHome = System.getProperty("user.home")
}}

group = '{group}'
version = '{version}'

java {{
    toolchain {{
        languageVersion.set(JavaLanguageVersion.of(25))
    }}
}}

repositories {{
    mavenCentral()
}}

dependencies {{
    compileOnly(files(
        project.findProperty('hytaleServerJar') ?:
        "$userHome/AppData/Roaming/Hytale/install/release/package/game/latest/Server/HytaleServer.jar"
    ))
}}

processResources {{
    var expandProps = [
        'name'          : project.name,
        'version'       : project.version,
        'group'         : project.group,
        'description'   : project.description ?: '',
    ]
    filesMatching(['manifest.json']) {{
        expand expandProps
    }}
    inputs.properties(expandProps)
}}
"#
    )
}

fn generate_settings_gradle(name: &str) -> String {
    format!(
        r#"pluginManagement {{
    repositories {{
        mavenCentral()
        gradlePluginPortal()
    }}
}}

plugins {{
    id("org.gradle.toolchains.foojay-resolver-convention") version "1.0.0"
}}

rootProject.name = '{name}'
"#
    )
}

fn generate_gradle_properties() -> String {
    r#"org.gradle.daemon=true
org.gradle.parallel=true
org.gradle.jvmargs=-Xmx1024m -XX:-UseGCOverheadLimit -Dfile.encoding=UTF-8
org.gradle.java.installations.auto-download=true
"#.to_string()
}

fn to_pascal_case(s: &str) -> String {
    s.split(|c: char| c == '-' || c == '_' || c == ' ')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let upper: String = first.to_uppercase().collect();
                    upper + &chars.as_str().to_lowercase()
                }
                None => String::new(),
            }
        })
        .collect()
}
