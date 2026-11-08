use crate::ini_parser::{IniFile, strip_quotes};
use crate::package::Package;
use crate::paths;
use std::fs;
use std::io::Write;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BotfileError {
    #[error("Couldn't create Botfile at '{path}': {source}")]
    FailedToCreateBotfile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("Couldn't write to Botfile at '{path}': {source}")]
    FailedToWriteBotfile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error(
        "'add' command requires two arguments: <author/project> <version>\nUsage: bot add author/project v1.0.0"
    )]
    NoAddArgument,

    #[error(
        "'remove' command requires at least one argument: <author/project>\nUsage: bot remove author/project"
    )]
    NoRemoveArgument,

    #[error("Botfile not found at '{path}'. Run 'bot init' first.")]
    MissingBotfile { path: String },

    #[error("Couldn't read Botfile at '{path}': {source}")]
    CouldNotReadBotfile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("Package '{package}' must be in format 'author/project'")]
    BadFormat { package: String },

    #[error("{context}: {source}")]
    IoError {
        context: String,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Path(#[from] crate::paths::PathError),

    #[error(
        "Can't unpack dependencies because you have a file named 'addons' at '{path}'. The addons directory should be a directory, not a file!"
    )]
    AddonsFileExists { path: String },

    #[error("Failed to create directory '{path}': {source}")]
    FailedToCreateDirectory {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    GodotAddons(#[from] crate::godot_addons::GodotAddonsError),

    #[error(transparent)]
    GodotProject(#[from] crate::godot_project::GodotProjectError),

    #[error("Package '{package}' not found in Botfile")]
    PackageNotFound { package: String },
}

fn validate_package_spec(package_spec: &str) -> bool {
    package_spec.contains('/')
}

fn update_dependency(content: &str, package_spec: &str, version: &str) -> String {
    let mut ini = IniFile::parse(content);
    ini.set_value("deps", package_spec, &format!("\"{}\"", version));
    ini.to_string()
}

fn add_dependency(content: &str, package_spec: &str, version: &str) -> String {
    let mut ini = IniFile::parse(content);
    ini.set_value("deps", package_spec, &format!("\"{}\"", version));
    ini.to_string()
}

fn update_godot_version(content: &str, version: &str) -> String {
    let mut ini = IniFile::parse(content);
    ini.set_value("package", "godot_version", &format!("\"{}\"", version));
    ini.to_string()
}

fn parse_dependencies(content: &str) -> Vec<Package> {
    let ini = IniFile::parse(content);
    let mut packages = vec![];

    if let Some(deps_section) = ini.get_section("deps") {
        for (key, value) in deps_section.iter_ordered() {
            // Check if value is a JSON object - if so, use it as-is
            let line = if value.trim().starts_with('{') {
                format!("{} = {}", key, value.trim())
            } else {
                // Otherwise treat as quoted string
                let version = strip_quotes(value);
                format!("{} = \"{}\"", key, version)
            };
            match Package::from_str(&line) {
                Ok(pkg) => packages.push(pkg),
                Err(e) => crate::logger::warning(&format!("Skipping invalid dependency: {}", e)),
            }
        }
    }

    packages
}

/// Read the enable_plugins flag from [package] section. Defaults to true.
fn should_enable_plugins(content: &str) -> bool {
    let ini = IniFile::parse(content);

    if let Some(value) = ini.get_value("package", "enable_plugins") {
        let value_str = strip_quotes(value).to_lowercase();
        // Parse as boolean: true, false, 1, 0
        match value_str.as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => {
                crate::logger::warning(&format!(
                    "Invalid enable_plugins value '{}', defaulting to true",
                    value
                ));
                true
            }
        }
    } else {
        // Default to true if not specified
        true
    }
}

fn ensure_cache_directory() -> Result<(), BotfileError> {
    let cache_path_str = paths::mk_cache_path()?;
    let cache_path = Path::new(&cache_path_str);
    if !cache_path.exists() {
        crate::logger::info(&format!(
            "Creating cache directory at {}...",
            cache_path.display()
        ));
        fs::create_dir_all(cache_path).map_err(|e| BotfileError::FailedToCreateDirectory {
            path: cache_path_str.clone(),
            source: e,
        })?;
    }
    Ok(())
}

fn ensure_addons_directory() -> Result<(), BotfileError> {
    let addons_path_str = paths::mk_addons_path()?;
    let addons_path = Path::new(&addons_path_str);

    if addons_path.exists() && addons_path.is_file() {
        return Err(BotfileError::AddonsFileExists {
            path: addons_path_str.clone(),
        });
    }

    if !addons_path.exists() {
        crate::logger::info("Creating addons directory...");
        fs::create_dir(addons_path).map_err(|e| BotfileError::FailedToCreateDirectory {
            path: addons_path_str.clone(),
            source: e,
        })?;
        crate::logger::success("Addons directory created");
    }
    Ok(())
}

fn ensure_godotbot_addon() -> Result<(), BotfileError> {
    let addons_path_str = paths::mk_addons_path()?;
    let godotbot_path = Path::new(&addons_path_str).join("godotbot");

    if !godotbot_path.exists() {
        crate::logger::info("Installing Godot editor plugin...");
        crate::godot_addons::extract_addons(&addons_path_str)?;
        crate::logger::success("Installed godotbot addon (Bot.file() API + editor UI)");
    }

    Ok(())
}

fn get_project_name(botfile_path: &str) -> Result<String, BotfileError> {
    let content =
        fs::read_to_string(botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.to_string(),
            source: e,
        })?;

    let ini = IniFile::parse(&content);

    if let Some(name) = ini.get_value("package", "name") {
        return Ok(strip_quotes(name).to_string());
    }

    paths::get_current_dir_name().map_err(|e| e.into())
}

fn get_godot_version(botfile_path: &str) -> Result<Option<String>, BotfileError> {
    let content =
        fs::read_to_string(botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.to_string(),
            source: e,
        })?;

    let ini = IniFile::parse(&content);

    if let Some(version) = ini.get_value("package", "godot_version") {
        return Ok(Some(strip_quotes(version).to_string()));
    }

    Ok(None)
}

pub fn init(args: Vec<String>, godot_version: Option<&str>) -> Result<(), BotfileError> {
    if !args.is_empty() {
        let target_path = Path::new(&args[0]);

        if !target_path.exists() {
            crate::logger::info(&format!(
                "Creating directory '{}'...",
                target_path.display()
            ));
            fs::create_dir_all(target_path).map_err(|e| BotfileError::FailedToCreateDirectory {
                path: args[0].clone(),
                source: e,
            })?;
            crate::logger::success(&format!("Created directory '{}'", target_path.display()));
        }

        if !target_path.is_dir() {
            return Err(BotfileError::IoError {
                context: format!(
                    "Path '{}' exists but is not a directory",
                    target_path.display()
                ),
                source: std::io::Error::new(std::io::ErrorKind::NotADirectory, "not a directory"),
            });
        }

        std::env::set_current_dir(target_path).map_err(|e| BotfileError::IoError {
            context: format!("Failed to change to directory '{}'", target_path.display()),
            source: e,
        })?;
        crate::logger::info(&format!(
            "Initializing project in '{}'",
            target_path.display()
        ));
    }

    let botfile_path = paths::full_botfile_path()?;
    let exists = fs::exists(&botfile_path).map_err(|e| BotfileError::IoError {
        context: format!("Failed to check if Botfile exists at '{}'", botfile_path),
        source: e,
    })?;

    // Determine Godot version to use
    // Priority: CLI flag > existing Botfile > default
    let version_to_use = if let Some(cli_version) = godot_version {
        cli_version.to_string()
    } else if exists {
        match get_godot_version(&botfile_path)? {
            Some(existing_version) => existing_version,
            None => {
                // Botfile exists but has no version - use default
                crate::logger::info(&format!(
                    "No Godot version found in Botfile, using default: {}",
                    crate::godot_version::default_godot_version()
                ));
                crate::godot_version::default_godot_version().to_string()
            }
        }
    } else {
        crate::godot_version::default_godot_version().to_string()
    };

    // Validate the version
    if let Some(warning) = crate::godot_version::validate_version(&version_to_use) {
        return Err(BotfileError::IoError {
            context: format!("Invalid Godot version: {}", warning),
            source: std::io::Error::new(std::io::ErrorKind::InvalidInput, warning),
        });
    }

    let project_name = if !exists {
        crate::logger::info("Creating Botfile");
        let dir_name = paths::get_current_dir_name()?;
        let content = format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\ngodot_version = \"{}\"\n\n[deps]",
            dir_name, version_to_use
        );
        let mut file =
            fs::File::create("Botfile").map_err(|e| BotfileError::FailedToCreateBotfile {
                path: "Botfile".to_string(),
                source: e,
            })?;

        file.write_all(content.as_bytes())
            .map_err(|e| BotfileError::FailedToWriteBotfile {
                path: "Botfile".to_string(),
                source: e,
            })?;
        crate::logger::success("Botfile created");
        dir_name
    } else {
        crate::logger::info("Botfile already exists");

        // Check if we need to update the godot_version in the existing Botfile
        let existing_version = get_godot_version(&botfile_path)?;
        let needs_update = match existing_version {
            Some(ref existing) => existing != &version_to_use,
            None => true, // No version in Botfile, need to add it
        };

        if needs_update {
            let content = fs::read_to_string(&botfile_path).map_err(|e| {
                BotfileError::CouldNotReadBotfile {
                    path: botfile_path.clone(),
                    source: e,
                }
            })?;

            let new_content = update_godot_version(&content, &version_to_use);

            fs::write(&botfile_path, new_content).map_err(|e| {
                BotfileError::FailedToWriteBotfile {
                    path: botfile_path.clone(),
                    source: e,
                }
            })?;

            if existing_version.is_some() {
                crate::logger::info(&format!(
                    "Updated godot_version to {} in Botfile",
                    version_to_use
                ));
            } else {
                crate::logger::info(&format!(
                    "Added godot_version = \"{}\" to Botfile",
                    version_to_use
                ));
            }
        }

        get_project_name(&botfile_path)?
    };

    ensure_addons_directory()?;

    crate::logger::info("Installing Godot editor plugin...");
    crate::godot_addons::extract_addons(&paths::mk_addons_path()?)?;
    crate::logger::success("Installed godotbot addon (Bot.file() API + editor UI)");

    crate::logger::info("Configuring project.godot...");
    crate::godot_project::ensure_project_godot(&project_name, &version_to_use)?;
    crate::logger::success("project.godot configured");

    Ok(())
}

pub fn add(args: Vec<String>) -> Result<(), BotfileError> {
    if args.len() < 2 {
        return Err(BotfileError::NoAddArgument);
    }

    let package_spec = &args[0];
    let version = &args[1];

    if !validate_package_spec(package_spec) {
        return Err(BotfileError::BadFormat {
            package: package_spec.clone(),
        });
    }

    let botfile_path = paths::full_botfile_path()?;
    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let new_content = if content.contains(package_spec) {
        crate::logger::warning(&format!(
            "{} is already in Botfile. Updating version...",
            package_spec
        ));
        update_dependency(&content, package_spec, version)
    } else {
        add_dependency(&content, package_spec, version)
    };

    fs::write(&botfile_path, new_content).map_err(|e| BotfileError::FailedToWriteBotfile {
        path: botfile_path.clone(),
        source: e,
    })?;

    if content.contains(package_spec) {
        crate::logger::success(&format!("Updated {} to {}", package_spec, version));
    } else {
        crate::logger::success(&format!("Added {} {} to Botfile", package_spec, version));
    }

    Ok(())
}

pub fn update(args: Vec<String>) -> Result<(), BotfileError> {
    let botfile_path = paths::full_botfile_path()?;

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let packages = parse_dependencies(&content);

    if packages.is_empty() {
        crate::logger::info("No dependencies found in Botfile");
        return Ok(());
    }

    let packages_to_update: Vec<_> = if args.is_empty() {
        packages
    } else {
        packages
            .into_iter()
            .filter(|p| {
                let spec = format!("{}/{}", p.author, p.name);
                args.contains(&spec)
            })
            .collect()
    };

    if packages_to_update.is_empty() {
        crate::logger::warning("No matching packages found to update");
        return Ok(());
    }

    crate::logger::info(&format!(
        "Updating {} package(s)...",
        packages_to_update.len()
    ));

    let mut updated_count = 0;
    let mut new_content = content.clone();

    for package in &packages_to_update {
        crate::logger::verbose(&format!("Checking {}/{}", package.author, package.name));

        match crate::github::fetch_latest_release(&package.author, &package.name) {
            Ok(latest) => {
                if crate::github::compare_versions(&package.version, &latest.tag_name) {
                    crate::logger::info(&format!(
                        "Updating {}/{}: {} → {}",
                        package.author, package.name, package.version, latest.tag_name
                    ));

                    new_content = update_dependency(
                        &new_content,
                        &format!("{}/{}", package.author, package.name),
                        &latest.tag_name,
                    );

                    updated_count += 1;
                } else {
                    crate::logger::verbose(&format!(
                        "  {}/{} is already up to date",
                        package.author, package.name
                    ));
                }
            }
            Err(e) => {
                crate::logger::warning(&format!(
                    "Could not check {}/{}: {}",
                    package.author, package.name, e
                ));
            }
        }
    }

    if updated_count > 0 {
        fs::write(&botfile_path, new_content).map_err(|e| BotfileError::FailedToWriteBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

        crate::logger::success(&format!("Updated {} package(s) in Botfile", updated_count));
        crate::logger::info("Run 'bot install' to install updated packages");
    } else {
        crate::logger::success("All packages are already up to date!");
    }

    Ok(())
}

pub fn outdated() -> Result<(), BotfileError> {
    let botfile_path = paths::full_botfile_path()?;

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let packages = parse_dependencies(&content);

    if packages.is_empty() {
        crate::logger::info("No dependencies found in Botfile");
        return Ok(());
    }

    crate::logger::info("Checking for outdated dependencies...");

    let mut outdated_count = 0;

    for package in &packages {
        crate::logger::verbose(&format!("Checking {}/{}", package.author, package.name));

        match crate::github::fetch_latest_release(&package.author, &package.name) {
            Ok(latest) => {
                if crate::github::compare_versions(&package.version, &latest.tag_name) {
                    println!("  ↑ {}/{}", package.author, package.name);
                    println!("    Current: {}", package.version);
                    println!("    Latest:  {}", latest.tag_name);
                    outdated_count += 1;
                } else {
                    crate::logger::verbose(&format!(
                        "  ✓ {}/{} is up to date",
                        package.author, package.name
                    ));
                }
            }
            Err(e) => {
                crate::logger::warning(&format!(
                    "Could not check {}/{}: {}",
                    package.author, package.name, e
                ));
            }
        }
    }

    if outdated_count == 0 {
        crate::logger::success("All dependencies are up to date!");
    } else {
        crate::logger::info(&format!("{} package(s) can be updated", outdated_count));
        crate::logger::info("Run 'bot update' to update all dependencies");
    }

    Ok(())
}

pub fn verify() -> Result<(), BotfileError> {
    crate::logger::info("Verifying Botfile...");

    let botfile_path = paths::full_botfile_path()?;

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    crate::logger::success("Botfile found");

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let packages = parse_dependencies(&content);

    if packages.is_empty() {
        crate::logger::warning("No dependencies found in Botfile");
        return Ok(());
    }

    crate::logger::info(&format!("Found {} dependencies", packages.len()));

    let mut all_valid = true;

    for package in &packages {
        print!(
            "  Checking {}/{} {}... ",
            package.author, package.name, package.version
        );

        // Try to fetch the release to see if it exists
        match package.verify() {
            Ok(true) => {
                println!("✓ Valid");
            }
            Ok(false) => {
                println!("✗ Not found");
                all_valid = false;
            }
            Err(e) => {
                println!("⚠ Could not verify: {}", e);
            }
        }
    }

    if all_valid {
        crate::logger::success("All dependencies are valid");
    } else {
        crate::logger::error("Some dependencies could not be found");
    }

    Ok(())
}

pub fn remove(args: Vec<String>) -> Result<(), BotfileError> {
    if args.is_empty() {
        return Err(BotfileError::NoRemoveArgument);
    }

    let package_spec = &args[0];
    let keep_files = args.contains(&"--keep".to_string());

    if !validate_package_spec(package_spec) {
        return Err(BotfileError::BadFormat {
            package: package_spec.clone(),
        });
    }

    let botfile_path = paths::full_botfile_path()?;
    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    if !content.contains(package_spec) {
        return Err(BotfileError::PackageNotFound {
            package: package_spec.clone(),
        });
    }

    // Remove the dependency from the Botfile
    let mut ini = IniFile::parse(&content);
    ini.remove_key("deps", package_spec);

    fs::write(&botfile_path, ini.to_string()).map_err(|e| BotfileError::FailedToWriteBotfile {
        path: botfile_path.clone(),
        source: e,
    })?;

    crate::logger::success(&format!("Removed {} from Botfile", package_spec));

    let all_direct = parse_dependencies(&content);
    let package = all_direct
        .iter()
        .find(|p| format!("{}/{}", p.author, p.name) == *package_spec)
        .cloned();
    let dependents = match &package {
        Some(p) => {
            let others: Vec<Package> = all_direct.iter().filter(|o| *o != p).cloned().collect();
            installed_dependents(p, &others)
        }
        None => vec![],
    };

    if !keep_files && !dependents.is_empty() {
        crate::logger::info(&format!(
            "Keeping addon files: still needed by {}",
            dependents.join(", ")
        ));
    } else if !keep_files {
        let installed_dir = match &package {
            Some(p) => p.find_installed_dir().map_err(|e| BotfileError::IoError {
                context: "Failed to look up installed addon".to_string(),
                source: e,
            })?,
            None => None,
        };

        if let (Some(package), Some(addon_dir)) = (package, installed_dir) {
            let mut plugins: Vec<String> = package
                .plugin_config_path()
                .ok()
                .flatten()
                .map(|p| format!("res://{}", p))
                .into_iter()
                .collect();
            let dir_name = addon_dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();

            fs::remove_dir_all(&addon_dir).map_err(|e| BotfileError::IoError {
                context: format!("Failed to delete directory '{}'", addon_dir.display()),
                source: e,
            })?;
            crate::logger::success(&format!("Deleted {} from addons/", dir_name));

            // Entries older versions may have written under the package name, unless
            // a directory with exactly that name still exists
            let remaining: Vec<String> = fs::read_dir(paths::mk_addons_path()?)
                .map(|entries| {
                    entries
                        .filter_map(|e| e.ok())
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            for name in package.legacy_dir_names() {
                let plugin = format!("res://addons/{}/plugin.cfg", name);
                if !remaining.contains(&name) && !plugins.contains(&plugin) {
                    plugins.push(plugin);
                }
            }

            match crate::godot_project::disable_plugins(&plugins) {
                Ok(removed) => {
                    for plugin in removed {
                        crate::logger::success(&format!("Disabled plugin {}", plugin));
                    }
                }
                Err(e) => crate::logger::warning(&format!("Failed to disable plugins: {}", e)),
            }
        }
    } else {
        crate::logger::info("Keeping addon files (--keep flag specified)");
    }

    Ok(())
}

/// Packages reachable from `roots` (through installed Botfiles) that depend on `target`
fn installed_dependents(target: &Package, roots: &[Package]) -> Vec<String> {
    let mut dependents = Vec::new();
    let mut visited = std::collections::HashSet::new();
    let mut queue: Vec<Package> = roots.to_vec();

    while let Some(pkg) = queue.pop() {
        let id = format!("{}/{}", pkg.author, pkg.name);
        if !visited.insert(id.clone()) {
            continue;
        }
        for dep in pkg.read_dependencies().unwrap_or_default() {
            if dep.author == target.author && dep.name == target.name {
                if !dependents.contains(&id) {
                    dependents.push(id.clone());
                }
            } else {
                queue.push(dep);
            }
        }
    }

    dependents.sort();
    dependents
}

pub fn list() -> Result<(), BotfileError> {
    let botfile_path = paths::full_botfile_path()?;

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let packages = parse_dependencies(&content);

    if packages.is_empty() {
        crate::logger::info("No dependencies found in Botfile");
        return Ok(());
    }

    crate::logger::info("Dependencies in Botfile:");

    let addons_path = paths::mk_addons_path()?;
    let addons_exists = Path::new(&addons_path).exists();

    for package in &packages {
        let installed = package.find_installed_dir().ok().flatten().is_some();

        if installed {
            println!(
                "  ✓ {}/{} @ {} [installed]",
                package.author, package.name, package.version
            );
        } else {
            println!(
                "  ○ {}/{} @ {} [not installed]",
                package.author, package.name, package.version
            );
        }
    }

    if !addons_exists {
        crate::logger::info("Run 'bot install' to install dependencies");
    }

    Ok(())
}

pub fn install(args: Vec<String>) -> Result<(), BotfileError> {
    use rayon::prelude::*;

    let custom_botfile = !args.is_empty();
    let botfile_path = if custom_botfile {
        args[0].clone()
    } else {
        paths::full_botfile_path()?
    };

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone(),
        });
    }

    let content =
        fs::read_to_string(&botfile_path).map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let direct_deps = parse_dependencies(&content);
    let enable_plugins = should_enable_plugins(&content);

    if enable_plugins {
        crate::logger::verbose("Auto-enable plugins: enabled");
    } else {
        crate::logger::verbose("Auto-enable plugins: disabled");
    }

    ensure_cache_directory()?;
    ensure_addons_directory()?;
    ensure_godotbot_addon()?;

    if direct_deps.is_empty() {
        crate::logger::info("No dependencies to install");
        prune_unneeded_installs(&[])?;
        return Ok(());
    }

    crate::logger::info("Resolving dependencies...");

    let (all_deps, resolution_complete) = resolve_transitive_dependencies(&direct_deps)?;
    let total = all_deps.len();
    let transitive = total - direct_deps.len();

    crate::logger::info(&format!(
        "Found {} total dependencies ({} direct, {} transitive)",
        total,
        direct_deps.len(),
        transitive
    ));

    crate::logger::info(&format!("Installing {} package(s)...", total));

    let packages_vec: Vec<&Package> = all_deps.values().collect();
    let download_results: Vec<_> = packages_vec
        .par_iter()
        .map(|package| match package.download() {
            Ok(_) => Ok(*package),
            Err(e) => {
                crate::logger::error(&format!(
                    "Failed to download {}/{}: {}",
                    package.author, package.name, e
                ));
                Err(e)
            }
        })
        .collect();

    let mut success_count = 0;
    let mut installed = Vec::new();
    let mut current_plugins = Vec::new();
    for result in download_results {
        match result {
            Ok(package) => {
                let install_dir = match package.extract() {
                    Ok(dir) => dir,
                    Err(e) => {
                        crate::logger::error(&format!(
                            "Failed to extract {}/{}: {}",
                            package.author, package.name, e
                        ));
                        crate::logger::info("  Skipping this package...");
                        continue;
                    }
                };
                installed.push((package, install_dir));

                let plugin_path = package.plugin_config_path().ok().flatten();
                if let Some(path) = &plugin_path {
                    current_plugins.push(format!("res://{}", path));
                }

                // Auto-enable plugin if it has plugin.cfg and enable_plugins is true
                if enable_plugins && let Some(plugin_path) = plugin_path {
                    if let Err(e) = crate::godot_project::enable_plugin(&plugin_path) {
                        crate::logger::warning(&format!(
                            "Failed to auto-enable plugin {}: {}",
                            package.name, e
                        ));
                    } else {
                        crate::logger::verbose(&format!("Auto-enabled plugin: {}", plugin_path));
                    }
                }

                let dep_type = if direct_deps.iter().any(|p| p.name == package.name) {
                    "direct"
                } else {
                    "transitive"
                };
                crate::logger::success(&format!(
                    "Installed {}/{} {} ({})",
                    package.author, package.name, package.version, dep_type
                ));
                success_count += 1;
            }
            Err(_) => {
                // Already logged the error
                continue;
            }
        }
    }

    cleanup_legacy_installs(&installed, &current_plugins)?;

    // Pruning relies on knowing the full dependency tree. If anything failed, a
    // package's own dependencies may be missing from it, so leave everything in place.
    if resolution_complete && success_count == total {
        prune_unneeded_installs(&installed)?;
    } else {
        crate::logger::verbose("Skipping removal of unneeded addons: not every package resolved");
    }

    crate::logger::success(&format!(
        "Installation complete! ({}/{} packages)",
        success_count, total
    ));
    Ok(())
}

/// Remove addons bot installed that nothing in `keep` needs anymore, and their
/// enabled-plugin entries.
fn prune_unneeded_installs(keep: &[(&Package, std::path::PathBuf)]) -> Result<(), BotfileError> {
    let addons_path = paths::mk_addons_path()?;
    let removed =
        crate::package::prune_unneeded_installs(Path::new(&addons_path), keep).map_err(|e| {
            BotfileError::IoError {
                context: "Failed to remove unneeded addons".to_string(),
                source: e,
            }
        })?;

    for dir in &removed {
        crate::logger::info(&format!("Removed addons/{}/ (no longer needed)", dir));
    }

    let plugins: Vec<String> = removed
        .iter()
        .map(|dir| format!("res://addons/{}/plugin.cfg", dir))
        .collect();
    if let Err(e) = crate::godot_project::disable_plugins(&plugins) {
        crate::logger::warning(&format!("Failed to disable removed plugins: {}", e));
    }

    Ok(())
}

/// Remove addon dirs and enabled-plugin entries left by bot <= 0.0.29, which named
/// install dirs after the package instead of the addon's own directory.
fn cleanup_legacy_installs(
    installed: &[(&Package, std::path::PathBuf)],
    current_plugins: &[String],
) -> Result<(), BotfileError> {
    let addons_path = paths::mk_addons_path()?;
    let cleanup = crate::package::cleanup_legacy_installs(
        Path::new(&addons_path),
        installed,
        current_plugins,
    )
    .map_err(|e| BotfileError::IoError {
        context: "Failed to remove old addon directories".to_string(),
        source: e,
    })?;

    for dir in &cleanup.removed_dirs {
        crate::logger::info(&format!("Removed old install addons/{}/", dir));
    }
    for dir in &cleanup.kept_dirs {
        crate::logger::warning(&format!(
            "addons/{}/ may be a leftover copy from an older bot version, but it doesn't \
             match what was just installed, so it was left alone. Delete it if it's a duplicate.",
            dir
        ));
    }

    match crate::godot_project::disable_plugins(&cleanup.stale_plugins) {
        Ok(removed) => {
            for plugin in removed {
                crate::logger::info(&format!("Removed stale plugin entry {}", plugin));
            }
        }
        Err(e) => crate::logger::warning(&format!("Failed to remove stale plugin entries: {}", e)),
    }

    Ok(())
}

/// Resolve transitive dependencies using BFS traversal.
///
/// Algorithm:
/// 1. Start with direct dependencies in queue
/// 2. For each package: download, extract, read its Botfile
/// 3. Add newly discovered dependencies to queue
/// 4. Detect cycles using visited set
/// 5. Handle version conflicts with "first wins" strategy
///
/// Returns HashMap<name, Package> for deduplication by package name, and whether
/// every package was downloaded and had its Botfile read (false means the tree may
/// be missing dependencies).
fn resolve_transitive_dependencies(
    direct_deps: &[Package],
) -> Result<(std::collections::HashMap<String, Package>, bool), BotfileError> {
    use std::collections::{HashMap, HashSet};

    let mut resolved = HashMap::new(); // name -> Package (final resolved set)
    let mut visited = HashSet::new(); // author/name (prevent re-processing)
    let mut queue = Vec::new(); // BFS queue

    let mut complete = true;

    // Seed queue with direct dependencies
    for pkg in direct_deps {
        let key = pkg.name.clone();
        if let Some(existing) = resolved.get(&key) {
            warn_same_name(existing, pkg, "the Botfile");
            continue;
        }
        resolved.insert(key.clone(), pkg.clone());
        queue.push(pkg.clone());
    }

    while let Some(pkg) = queue.pop() {
        let key = format!("{}/{}", pkg.author, pkg.name);

        if visited.contains(&key) {
            continue; // Already processed this package
        }
        visited.insert(key.clone());

        // Download and extract to read nested Botfile
        if let Err(e) = pkg.download() {
            crate::logger::warning(&format!(
                "Failed to download {}/{}: {}",
                pkg.author, pkg.name, e
            ));
            complete = false;
            continue;
        }
        if let Err(e) = pkg.extract() {
            crate::logger::warning(&format!(
                "Failed to extract {}/{}: {}",
                pkg.author, pkg.name, e
            ));
            complete = false;
            continue;
        }

        match pkg.read_dependencies() {
            Ok(transitive_deps) => {
                for dep in transitive_deps {
                    let dep_key = dep.name.clone();

                    // Version conflict detection
                    if let Some(existing) = resolved.get(&dep_key) {
                        if existing.author != dep.author {
                            warn_same_name(existing, &dep, &format!("{}/{}", pkg.author, pkg.name));
                        } else if existing.version != dep.version {
                            crate::logger::warning(&format!(
                                "Version conflict for '{}': {} vs {} (from {})",
                                dep_key, existing.version, dep.version, pkg.name
                            ));
                            crate::logger::warning(&format!(
                                "Using version {} (prioritizing earlier resolution)",
                                existing.version
                            ));
                            continue;
                        }
                    } else {
                        // New dependency discovered
                        resolved.insert(dep_key.clone(), dep.clone());
                        queue.push(dep);
                    }
                }
            }
            Err(e) => {
                crate::logger::warning(&format!(
                    "Failed to read Botfile for {}/{}: {}",
                    pkg.author, pkg.name, e
                ));
                complete = false;
            }
        }
    }

    Ok((resolved, complete))
}

/// Two different packages share a name. Only one can be installed, because packages
/// are tracked by name and would most likely land in the same addons/ directory.
fn warn_same_name(kept: &Package, skipped: &Package, required_by: &str) {
    crate::logger::warning(&format!(
        "{}/{} (required by {}) has the same name as {}/{}; only {}/{} will be installed",
        skipped.author, skipped.name, required_by, kept.author, kept.name, kept.author, kept.name
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===== validate_package_spec() =====

    #[test]
    fn test_validate_package_spec_valid() {
        assert!(validate_package_spec("author/repo"));
        assert!(validate_package_spec("cool-dev/awesome-plugin"));
        assert!(validate_package_spec("a/b"));
    }

    #[test]
    fn test_validate_package_spec_invalid() {
        assert!(!validate_package_spec("invalid"));
        assert!(!validate_package_spec(""));
        assert!(!validate_package_spec("nosl ash"));
    }

    #[test]
    fn test_validate_package_spec_multiple_slashes() {
        assert!(validate_package_spec("author/repo/extra"));
    }

    // ===== add_dependency() =====

    #[test]
    fn test_add_dependency_to_empty_deps() {
        let content = "[package]\nname = \"test\"\n\n[deps]\n";
        let result = add_dependency(content, "author/repo", "v1.0.0");

        assert!(result.contains("[deps]"));
        assert!(result.contains("author/repo"));
        assert!(result.contains("v1.0.0"));
    }

    #[test]
    fn test_add_dependency_to_existing_deps() {
        let content = "[package]\nname = \"test\"\n\n[deps]\nexisting/package = \"v1.0.0\"\n";
        let result = add_dependency(content, "new/package", "v2.0.0");

        assert!(result.contains("existing/package"));
        assert!(result.contains("new/package"));
    }

    // ===== update_dependency() =====

    #[test]
    fn test_update_dependency_existing() {
        let content = "[package]\nname = \"test\"\n\n[deps]\nauthor/repo = \"v1.0.0\"\n";
        let result = update_dependency(content, "author/repo", "v2.0.0");

        assert!(result.contains("v2.0.0"));
        assert!(!result.contains("v1.0.0"));
    }

    #[test]
    fn test_update_dependency_adds_if_not_exists() {
        let content = "[package]\nname = \"test\"\n\n[deps]\n";
        let result = update_dependency(content, "author/repo", "v1.0.0");

        assert!(result.contains("author/repo"));
        assert!(result.contains("v1.0.0"));
    }

    // ===== parse_dependencies() =====

    #[test]
    fn test_parse_dependencies_empty() {
        let content = "[package]\nname = \"test\"\n\n[deps]\n";
        let packages = parse_dependencies(content);
        assert_eq!(packages.len(), 0);
    }

    #[test]
    fn test_parse_dependencies_single() {
        let content = "[package]\nname = \"test\"\n\n[deps]\nauthor/repo = \"v1.0.0\"\n";
        let packages = parse_dependencies(content);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].author, "author");
        assert_eq!(packages[0].name, "repo");
        assert_eq!(packages[0].version, "v1.0.0");
    }

    #[test]
    fn test_parse_dependencies_multiple() {
        let content = "[package]\nname = \"test\"\n\n[deps]\nauthor1/repo1 = \"v1.0.0\"\nauthor2/repo2 = \"v2.0.0\"\n";
        let packages = parse_dependencies(content);
        assert_eq!(packages.len(), 2);
    }

    #[test]
    fn test_parse_dependencies_strips_quotes() {
        let content = "[package]\nname = \"test\"\n\n[deps]\nauthor/repo = \"v1.0.0\"\n";
        let packages = parse_dependencies(content);
        // Version should not have quotes
        assert_eq!(packages[0].version, "v1.0.0");
    }

    #[test]
    fn test_parse_dependencies_with_local_paths() {
        let content =
            "[package]\nname = \"test\"\n\n[deps]\nmy-addon = { \"path\": \"../local\" }\n";
        let packages = parse_dependencies(content);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "my-addon");
        match &packages[0].source {
            crate::package::PackageSource::Local { path } => {
                assert_eq!(path, "../local");
            }
            _ => panic!("Expected local package source"),
        }
    }

    #[test]
    fn test_parse_dependencies_no_deps_section() {
        let content = "[package]\nname = \"test\"\nversion = \"1.0.0\"\n";
        let packages = parse_dependencies(content);
        assert_eq!(packages.len(), 0);
    }
}
