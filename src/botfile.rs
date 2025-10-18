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
    MissingBotfile { path: String },
    CouldNotReadBotfile { path: String, source: std::io::Error },
    BadFormat { package: String },
    IoError { context: String, source: std::io::Error },
    Path(crate::paths::PathError),
    AddonsFileExists { path: String },
    FailedToCreateDirectory { path: String, source: std::io::Error },
    GodotAddons(crate::godot_addons::GodotAddonsError),
    GodotProject(crate::godot_project::GodotProjectError),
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
            if let Some(equals_pos) = trimmed.find('=') {
                let value = trimmed[equals_pos + 1..].trim();
                // Remove quotes if present
                let name = value.trim_matches('"').trim_matches('\'');
                return Ok(name.to_string());
            }
        }
    }

    // Fallback to current directory name if not found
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

   // Create addons directory and extract Godot addons
   ensure_addons_directory()?;

   println!("Installing Godot editor plugins...");
   let addons_path = paths::mk_addons_path()?;
   crate::godot_addons::extract_addons(&addons_path)?;
   println!("✓ Installed require addon");
   println!("✓ Installed godotbot addon");

   // Create or update project.godot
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
        eprintln!("⚠ Warning: {} is already in Botfile. Updating version...", package_spec);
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

pub fn install(args: Vec<String>) -> Result<(), BotfileError> {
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

    // Resolve all transitive dependencies
    let all_deps = resolve_transitive_dependencies(&direct_deps)?;

    let total = all_deps.len();
    let direct_count = direct_deps.len();
    let transitive_count = total - direct_count;

    println!("Found {} total dependencies ({} direct, {} transitive)",
             total, direct_count, transitive_count);
    println!();

    // Install all dependencies (both direct and transitive)
    for (name, package) in &all_deps {
        if let Err(e) = package.download() {
            eprintln!("✗ Failed to download {}/{}: {}", package.author, package.name, e);
            eprintln!("  Skipping this package...");
            continue;
        }

        if let Err(e) = package.extract() {
            eprintln!("✗ Failed to extract {}/{}: {}", package.author, package.name, e);
            eprintln!("  Skipping this package...");
            continue;
        }

        let dep_type = if direct_deps.iter().any(|p| &p.name == name) {
            "direct"
        } else {
            "transitive"
        };
        println!("✓ Installed {}/{} {} ({})", package.author, package.name, package.version, dep_type);
    }

    println!("\n✓ Installation complete!");
    Ok(())
}

/// Resolve all transitive dependencies from a list of direct dependencies
fn resolve_transitive_dependencies(direct_deps: &[Package]) -> Result<std::collections::HashMap<String, Package>, BotfileError> {
    use std::collections::{HashMap, HashSet};

    let mut resolved: HashMap<String, Package> = HashMap::new();
    let mut visited: HashSet<String> = HashSet::new();
    let mut queue: Vec<Package> = Vec::new();

    // Add direct dependencies with priority
    for pkg in direct_deps {
        let key = pkg.name.clone();
        resolved.insert(key.clone(), pkg.clone());
        queue.push(pkg.clone());
    }

    // Process dependencies breadth-first
    while let Some(pkg) = queue.pop() {
        let key = format!("{}/{}", pkg.author, pkg.name);

        if visited.contains(&key) {
            continue;
        }
        visited.insert(key.clone());

        // Download and extract if needed (for reading Botfile)
        if let Err(e) = pkg.download() {
            eprintln!("✗ Warning: Failed to download {}/{}: {}", pkg.author, pkg.name, e);
            continue;
        }
        if let Err(e) = pkg.extract() {
            eprintln!("✗ Warning: Failed to extract {}/{}: {}", pkg.author, pkg.name, e);
            continue;
        }

        // Read its dependencies
        match pkg.read_dependencies() {
            Ok(transitive_deps) => {
                for dep in transitive_deps {
                    let dep_key = dep.name.clone();

                    // Check for conflicts
                    if let Some(existing) = resolved.get(&dep_key) {
                        if existing.version != dep.version {
                            eprintln!("⚠ Warning: Version conflict for '{}': {} vs {} (from {})",
                                dep_key, existing.version, dep.version, pkg.name);
                            eprintln!("  Using version {} (prioritizing earlier resolution)", existing.version);
                            continue;
                        }
                    } else {
                        // Add new transitive dependency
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
