use std::fs;
use std::io::Write;
use std::path::Path;
use crate::paths;
use crate::package::Package;

#[derive(Debug)]
pub enum BotfileError {
    FailedToCreateBotfile,
    FailedToWriteBotfileContent,
    NoAddArgument,
    MissingBotfile,
    CouldNotReadBotfile,
    BadFormat,
    Io(std::io::Error),
    Path(crate::paths::PathError),
    AddonsFileExists,
}

impl std::fmt::Display for BotfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FailedToCreateBotfile => write!(f, "Couldn't create Botfile"),
            Self::CouldNotReadBotfile => write!(f, "Couldn't read Botfile"),
            Self::FailedToWriteBotfileContent => write!(f, "Couldn't write to Botfile"),
            Self::NoAddArgument => write!(f, "'add' command requires two arguments: <author/project> <version>\nUsage: bot add author/project v1.0.0"),
            Self::MissingBotfile => write!(f, "Botfile not found. Run 'bot init' first."),
            Self::BadFormat => write!(f, "Package must be in format 'author/project'"),
            Self::Io(e) => write!(f, "IO error: {}", e),
            Self::Path(e) => write!(f, "Path error: {}", e),
            Self::AddonsFileExists => write!(f, "Can't unpack dependencies because you have a file named 'addons' in the root of your project. The addons directory should be a directory, not a file!"),
        }
    }
}

impl std::error::Error for BotfileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Path(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for BotfileError {
    fn from(err: std::io::Error) -> Self {
        BotfileError::Io(err)
    }
}

impl From<crate::paths::PathError> for BotfileError {
    fn from(err: crate::paths::PathError) -> Self {
        BotfileError::Path(err)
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
        fs::create_dir_all(cache_path)?;
    }
    Ok(())
}

fn ensure_addons_directory() -> Result<(), BotfileError> {
    let addons_path_str = paths::mk_addons_path()?;
    let addons_path = Path::new(&addons_path_str);

    if addons_path.exists() && addons_path.is_file() {
        return Err(BotfileError::AddonsFileExists);
    }

    if !addons_path.exists() {
        println!("addons dir does not exist. creating...");
        fs::create_dir(addons_path)?;
        println!("addons dir created");
    }
    Ok(())
}

pub fn init() -> Result<(), BotfileError> {
   let botfile_path = paths::full_botfile_path()?;
   let exists = fs::exists(&botfile_path)?;

   if exists {
       println!("Botfile detected. Nothing to do.");
       Ok(())
   } else {
       println!("Creating Botfile");
       let content = "[package]\nname = \"my-project\"\nversion = \"0.1.0\"\n\n[deps]";
       let mut file = fs::File::create("Botfile")
           .map_err(|_| BotfileError::FailedToCreateBotfile)?;

       file.write_all(content.as_bytes())
           .map_err(|_| BotfileError::FailedToWriteBotfileContent)?;

       Ok(())
   }
}

pub fn add(args: Vec<String>) -> Result<(), BotfileError> {
    if args.len() < 4 {
        return Err(BotfileError::NoAddArgument);
    }

    let package_spec = &args[2];
    let version = &args[3];

    if !validate_package_spec(package_spec) {
        return Err(BotfileError::BadFormat);
    }

    let botfile_path = paths::full_botfile_path()?;
    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile);
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|_| BotfileError::CouldNotReadBotfile)?;

    let new_content = if content.contains(package_spec) {
        eprintln!("⚠ Warning: {} is already in Botfile. Updating version...", package_spec);
        update_dependency(&content, package_spec, version)
    } else {
        add_dependency(&content, package_spec, version)
    };

    fs::write(&botfile_path, new_content)
        .map_err(|_| BotfileError::FailedToWriteBotfileContent)?;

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
        return Err(BotfileError::MissingBotfile);
    }

    let content = fs::read_to_string(&botfile_path)
        .map_err(|_| BotfileError::CouldNotReadBotfile)?;

    let packages = parse_dependencies(&content);
    ensure_cache_directory()?;
    ensure_addons_directory()?;

    for package in &packages {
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

        println!("✓ Installed {}/{} {}", package.author, package.name, package.version);
    }

    println!("\n✓ Installation complete!");
    Ok(())
}
