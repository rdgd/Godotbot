use std::fs;
use std::io::Write;
use std::path::Path;
use crate::paths;
use crate::package::Package;

#[derive(Debug)]
pub enum BotfileError {
    FailedToCreateBotfile { path: String, source: std::io::Error },
    FailedToWriteBotfile { path: String, source: std::io::Error },
    NoAddArgument,
    NoRemoveArgument,
    MissingBotfile { path: String },
    CouldNotReadBotfile { path: String, source: std::io::Error },
    BadFormat { package: String },
    IoError { context: String, source: std::io::Error },
    Path(crate::paths::PathError),
    AddonsFileExists { path: String },
    FailedToCreateDirectory { path: String, source: std::io::Error },
    GodotAddons(crate::godot_addons::GodotAddonsError),
    GodotProject(crate::godot_project::GodotProjectError),
    PackageNotFound { package: String },
}

impl std::fmt::Display for BotfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FailedToCreateBotfile { path, source } =>
                write!(f, "Couldn't create Botfile at '{}': {}", path, source),
            Self::CouldNotReadBotfile { path, source } =>
                write!(f, "Couldn't read Botfile at '{}': {}", path, source),
            Self::FailedToWriteBotfile { path, source } =>
                write!(f, "Couldn't write to Botfile at '{}': {}", path, source),
            Self::NoAddArgument =>
                write!(f, "'add' command requires two arguments: <author/project> <version>\nUsage: bot add author/project v1.0.0"),
            Self::NoRemoveArgument =>
                write!(f, "'remove' command requires at least one argument: <author/project>\nUsage: bot remove author/project"),
            Self::MissingBotfile { path } =>
                write!(f, "Botfile not found at '{}'. Run 'bot init' first.", path),
            Self::BadFormat { package } =>
                write!(f, "Package '{}' must be in format 'author/project'", package),
            Self::IoError { context, source } =>
                write!(f, "{}: {}", context, source),
            Self::Path(e) =>
                write!(f, "{}", e),
            Self::AddonsFileExists { path } =>
                write!(f, "Can't unpack dependencies because you have a file named 'addons' at '{}'. The addons directory should be a directory, not a file!", path),
            Self::FailedToCreateDirectory { path, source } =>
                write!(f, "Failed to create directory '{}': {}", path, source),
            Self::GodotAddons(e) =>
                write!(f, "{}", e),
            Self::GodotProject(e) =>
                write!(f, "{}", e),
            Self::PackageNotFound { package } =>
                write!(f, "Package '{}' not found in Botfile", package),
        }
    }
}

impl std::error::Error for BotfileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::FailedToCreateBotfile { source, .. } => Some(source),
            Self::FailedToWriteBotfile { source, .. } => Some(source),
            Self::CouldNotReadBotfile { source, .. } => Some(source),
            Self::IoError { source, .. } => Some(source),
            Self::FailedToCreateDirectory { source, .. } => Some(source),
            Self::Path(e) => Some(e),
            Self::GodotAddons(e) => Some(e),
            Self::GodotProject(e) => Some(e),
            _ => None,
        }
    }
}

impl From<crate::paths::PathError> for BotfileError {
    fn from(err: crate::paths::PathError) -> Self {
        BotfileError::Path(err)
    }
}

impl From<crate::godot_addons::GodotAddonsError> for BotfileError {
    fn from(err: crate::godot_addons::GodotAddonsError) -> Self {
        BotfileError::GodotAddons(err)
    }
}

impl From<crate::godot_project::GodotProjectError> for BotfileError {
    fn from(err: crate::godot_project::GodotProjectError) -> Self {
        BotfileError::GodotProject(err)
    }
}

fn validate_package_spec(package_spec: &str) -> bool {
    package_spec.contains('/')
}

fn update_dependency(content: &str, package_spec: &str, version: &str) -> String {
    let dep_line = format!("{} = \"{}\"", package_spec, version);
    let lines: Vec<&str> = content.lines().collect();
    let mut new_content = String::new();
    let mut in_deps = false;

    for line in lines {
        let trimmed = line.trim();
        if trimmed == "[deps]" {
            in_deps = true;
            new_content.push_str(line);
            new_content.push('\n');
        } else if in_deps && trimmed.starts_with(package_spec) {
            new_content.push_str(&dep_line);
            new_content.push('\n');
        } else {
            new_content.push_str(line);
            new_content.push('\n');
        }
    }

    new_content
}

fn add_dependency(content: &str, package_spec: &str, version: &str) -> String {
    let mut new_content = content.to_string();
    if !new_content.ends_with('\n') {
        new_content.push('\n');
    }
    new_content.push_str(&format!("{} = \"{}\"", package_spec, version));
    new_content.push('\n');
    new_content
}

fn parse_dependencies(content: &str) -> Vec<Package> {
    let mut packages = vec![];
    let mut in_section = false;

    for line in content.lines() {
        let l = line.trim();
        if l == "[deps]" {
            in_section = true;
        } else if !in_section {
            continue;
        } else if l.starts_with("[") {
            break;
        } else if !l.is_empty() {
            match Package::from_str(l) {
                Ok(pkg) => packages.push(pkg),
                Err(e) => eprintln!("✗ Warning: Skipping invalid dependency: {}", e),
            }
        }
    }

    packages
}

fn ensure_cache_directory() -> Result<(), BotfileError> {
    let cache_path_str = paths::mk_cache_path()?;
    let cache_path = Path::new(&cache_path_str);
    if !cache_path.exists() {
        println!("Creating cache directory at {}...", cache_path.display());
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
            path: addons_path_str.clone()
        });
    }

    if !addons_path.exists() {
        println!("addons dir does not exist. creating...");
        fs::create_dir(addons_path).map_err(|e| BotfileError::FailedToCreateDirectory {
            path: addons_path_str.clone(),
            source: e,
        })?;
        println!("addons dir created");
    }
    Ok(())
}

fn get_project_name(botfile_path: &str) -> Result<String, BotfileError> {
    let content = fs::read_to_string(botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.to_string(),
            source: e,
        })?;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("name") && trimmed.contains('=') {
            if let Some(eq_pos) = trimmed.find('=') {
                let val = trimmed[eq_pos + 1..].trim();
                let name = val.trim_matches('"').trim_matches('\'');
                return Ok(name.to_string());
            }
        }
    }

    paths::get_current_dir_name().map_err(|e| e.into())
}

pub fn init() -> Result<(), BotfileError> {
   let botfile_path = paths::full_botfile_path()?;
   let exists = fs::exists(&botfile_path).map_err(|e| BotfileError::IoError {
       context: format!("Failed to check if Botfile exists at '{}'", botfile_path),
       source: e,
   })?;

   let project_name = if !exists {
       println!("Creating Botfile");
       let dir_name = paths::get_current_dir_name()?;
       let content = format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n\n[deps]", dir_name);
       let mut file = fs::File::create("Botfile")
           .map_err(|e| BotfileError::FailedToCreateBotfile {
               path: "Botfile".to_string(),
               source: e,
           })?;

       file.write_all(content.as_bytes())
           .map_err(|e| BotfileError::FailedToWriteBotfile {
               path: "Botfile".to_string(),
               source: e,
           })?;
       println!("✓ Botfile created");
       dir_name
   } else {
       println!("Botfile already exists");
       get_project_name(&botfile_path)?
   };

   ensure_addons_directory()?;

   println!("Installing Godot editor plugins...");
   crate::godot_addons::extract_addons(&paths::mk_addons_path()?)?;
   println!("✓ Installed require addon");
   println!("✓ Installed godotbot addon");

   println!("Configuring project.godot...");
   crate::godot_project::ensure_project_godot(&project_name)?;
   println!("✓ project.godot configured");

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
            package: package_spec.clone()
        });
    }

    let botfile_path = paths::full_botfile_path()?;
    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone()
        });
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let new_content = if content.contains(package_spec) {
        eprintln!("Warning: {} is already in Botfile. Updating version...", package_spec);
        update_dependency(&content, package_spec, version)
    } else {
        add_dependency(&content, package_spec, version)
    };

    fs::write(&botfile_path, new_content)
        .map_err(|e| BotfileError::FailedToWriteBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    if content.contains(package_spec) {
        println!("✓ Updated {} to {}", package_spec, version);
    } else {
        println!("✓ Added {} {} to Botfile", package_spec, version);
    }

    Ok(())
}

pub fn update(args: Vec<String>) -> Result<(), BotfileError> {
    let botfile_path = paths::full_botfile_path()?;

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone()
        });
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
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
        packages.into_iter()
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

    crate::logger::info(&format!("Updating {} package(s)...", packages_to_update.len()));

    let mut updated_count = 0;
    let mut new_content = content.clone();

    for package in &packages_to_update {
        crate::logger::verbose(&format!("Checking {}/{}", package.author, package.name));

        match crate::github::fetch_latest_release(&package.author, &package.name) {
            Ok(latest) => {
                if crate::github::compare_versions(&package.version, &latest.tag_name) {
                    crate::logger::info(&format!("Updating {}/{}: {} → {}",
                        package.author, package.name, package.version, latest.tag_name));

                    new_content = update_dependency(&new_content,
                        &format!("{}/{}", package.author, package.name),
                        &latest.tag_name);

                    updated_count += 1;
                } else {
                    crate::logger::verbose(&format!("  {}/{} is already up to date", package.author, package.name));
                }
            }
            Err(e) => {
                crate::logger::warning(&format!("Could not check {}/{}: {}", package.author, package.name, e));
            }
        }
    }

    if updated_count > 0 {
        fs::write(&botfile_path, new_content)
            .map_err(|e| BotfileError::FailedToWriteBotfile {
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
            path: botfile_path.clone()
        });
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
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
                    println!("  {} {}/{}", "↑".to_string(), package.author, package.name);
                    println!("    Current: {}", package.version);
                    println!("    Latest:  {}", latest.tag_name);
                    outdated_count += 1;
                } else {
                    crate::logger::verbose(&format!("  ✓ {}/{} is up to date", package.author, package.name));
                }
            }
            Err(e) => {
                crate::logger::warning(&format!("Could not check {}/{}: {}", package.author, package.name, e));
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
            path: botfile_path.clone()
        });
    }

    crate::logger::success("Botfile found");

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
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
        print!("  Checking {}/{} {}... ", package.author, package.name, package.version);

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
            package: package_spec.clone()
        });
    }

    let botfile_path = paths::full_botfile_path()?;
    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone()
        });
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    if !content.contains(package_spec) {
        return Err(BotfileError::PackageNotFound {
            package: package_spec.clone()
        });
    }

    // Remove the dependency line from the content
    let lines: Vec<&str> = content.lines().collect();
    let mut new_content = String::new();

    for line in lines {
        let trimmed = line.trim();
        if !trimmed.starts_with(package_spec) {
            new_content.push_str(line);
            new_content.push('\n');
        }
    }

    fs::write(&botfile_path, new_content)
        .map_err(|e| BotfileError::FailedToWriteBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    crate::logger::success(&format!("Removed {} from Botfile", package_spec));

    if !keep_files {
        let pkg_name = package_spec.split('/').last().unwrap_or(package_spec);
        let addon_dir = format!("{}/{}", paths::mk_addons_path()?, pkg_name);

        if Path::new(&addon_dir).exists() {
            fs::remove_dir_all(&addon_dir).map_err(|e| BotfileError::IoError {
                context: format!("Failed to delete directory '{}'", addon_dir),
                source: e,
            })?;
            crate::logger::success(&format!("Deleted {} from addons/", pkg_name));
        }
    } else {
        crate::logger::info("Keeping addon files (--keep flag specified)");
    }

    Ok(())
}

pub fn list() -> Result<(), BotfileError> {
    let botfile_path = paths::full_botfile_path()?;

    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile {
            path: botfile_path.clone()
        });
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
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
        let addon_dir = format!("{}/{}", addons_path, package.name);
        let installed = Path::new(&addon_dir).exists();

        if installed {
            println!("  ✓ {}/{} @ {} [installed]", package.author, package.name, package.version);
        } else {
            println!("  ○ {}/{} @ {} [not installed]", package.author, package.name, package.version);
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
            path: botfile_path.clone()
        });
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|e| BotfileError::CouldNotReadBotfile {
            path: botfile_path.clone(),
            source: e,
        })?;

    let direct_deps = parse_dependencies(&content);
    ensure_cache_directory()?;
    ensure_addons_directory()?;

    if direct_deps.is_empty() {
        println!("No dependencies to install");
        return Ok(());
    }

    println!("Resolving dependencies...");

    let all_deps = resolve_transitive_dependencies(&direct_deps)?;
    let total = all_deps.len();
    let transitive = total - direct_deps.len();

    println!("Found {} total dependencies ({} direct, {} transitive)",
             total, direct_deps.len(), transitive);

    crate::logger::info(&format!("Installing {} package(s)...", total));

    let packages_vec: Vec<&Package> = all_deps.values().collect();
    let download_results: Vec<_> = packages_vec.par_iter()
        .map(|package| {
            match package.download() {
                Ok(_) => Ok(*package),
                Err(e) => {
                    crate::logger::error(&format!("Failed to download {}/{}: {}", package.author, package.name, e));
                    Err(e)
                }
            }
        })
        .collect();

    let mut success_count = 0;
    for result in download_results {
        match result {
            Ok(package) => {
                if let Err(e) = package.extract() {
                    crate::logger::error(&format!("Failed to extract {}/{}: {}", package.author, package.name, e));
                    crate::logger::info("  Skipping this package...");
                    continue;
                }

                let dep_type = if direct_deps.iter().any(|p| p.name == package.name) {
                    "direct"
                } else {
                    "transitive"
                };
                crate::logger::success(&format!("Installed {}/{} {} ({})", package.author, package.name, package.version, dep_type));
                success_count += 1;
            }
            Err(_) => {
                // Already logged the error
                continue;
            }
        }
    }

    crate::logger::success(&format!("Installation complete! ({}/{} packages)", success_count, total));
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
/// Returns HashMap<name, Package> for deduplication by package name.
fn resolve_transitive_dependencies(direct_deps: &[Package]) -> Result<std::collections::HashMap<String, Package>, BotfileError> {
    use std::collections::{HashMap, HashSet};

    let mut resolved = HashMap::new();  // name -> Package (final resolved set)
    let mut visited = HashSet::new();   // author/name (prevent re-processing)
    let mut queue = Vec::new();          // BFS queue

    // Seed queue with direct dependencies
    for pkg in direct_deps {
        let key = pkg.name.clone();
        resolved.insert(key.clone(), pkg.clone());
        queue.push(pkg.clone());
    }

    while let Some(pkg) = queue.pop() {
        let key = format!("{}/{}", pkg.author, pkg.name);

        if visited.contains(&key) {
            continue;  // Already processed this package
        }
        visited.insert(key.clone());

        // Download and extract to read nested Botfile
        if let Err(e) = pkg.download() {
            eprintln!("✗ Warning: Failed to download {}/{}: {}", pkg.author, pkg.name, e);
            continue;
        }
        if let Err(e) = pkg.extract() {
            eprintln!("✗ Warning: Failed to extract {}/{}: {}", pkg.author, pkg.name, e);
            continue;
        }

        match pkg.read_dependencies() {
            Ok(transitive_deps) => {
                for dep in transitive_deps {
                    let dep_key = dep.name.clone();

                    // Version conflict detection
                    if let Some(existing) = resolved.get(&dep_key) {
                        if existing.version != dep.version {
                            eprintln!("⚠ Warning: Version conflict for '{}': {} vs {} (from {})",
                                dep_key, existing.version, dep.version, pkg.name);
                            eprintln!("  Using version {} (prioritizing earlier resolution)", existing.version);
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
                eprintln!("✗ Warning: Failed to read Botfile for {}/{}: {}", pkg.author, pkg.name, e);
            }
        }
    }

    Ok(resolved)
}
