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
    BadFormat
}

impl std::fmt::Display for BotfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FailedToCreateBotfile => write!(f, "Couldn't create Botfile"),
            Self::CouldNotReadBotfile => write!(f, "Couldn't read Botfile"),
            Self::FailedToWriteBotfileContent => write!(f, "Couldn't write to Botfile"),
            Self::NoAddArgument => write!(f, "'add' command requires two arguments: <author/project> <version>\nUsage: bot add author/project v1.0.0"),
            Self::MissingBotfile => write!(f, "Botfile not found. Run 'bot init' first."),
            Self::BadFormat => write!(f, "Package must be in format 'author/project'")
        }
    }
}

impl std::error::Error for BotfileError {}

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

fn ensure_cache_directory() {
    let cache_path_str = paths::mk_cache_path();
    let cache_path = Path::new(&cache_path_str);
    if !cache_path.exists() {
        println!("Creating cache directory at {}...", cache_path.display());
        fs::create_dir_all(cache_path).expect("Failed to create cache directory");
    }
}

fn ensure_addons_directory() {
    let addons_path_str = paths::mk_addons_path();
    let addons_path = Path::new(&addons_path_str);

    if addons_path.exists() && addons_path.is_file() {
        panic!("Can't unpack dependencies because you have a file named addons in the root of your project. addons should be a directory!");
    }

    if !addons_path.exists() {
        println!("addons dir does not exist. creating...");
        fs::create_dir(addons_path).expect("Failed to create addons directory");
        println!("addons dir created");
    }
}

// TODO: Return and handle errors top level
pub fn init() -> Result<(), BotfileError> {
   let f = fs::exists(paths::full_botfile_path()).unwrap();
   if f {
       println!("Botfile detected. Nothing to do.");
       Ok(())
   } else {
       println!("Creating Botfile");
       let content = "[package]\nname = \"my-project\"\nversion = \"0.1.0\"\n\n[deps]";
       let mut file = match fs::File::create("Botfile") {
            Ok(f) => f,
            Err(_e) => return Err(BotfileError::FailedToCreateBotfile)
       };

       match file.write_all(content.as_bytes()) {
           Ok(_) => Ok(()),
           Err(_e) => Err(BotfileError::FailedToWriteBotfileContent)
       }
   }
}

// TODO: Return and handle errors top level
pub fn add(args: Vec<String>) -> Result<(), BotfileError> {
    if args.len() < 4 {
        return Err(BotfileError::NoAddArgument);
    }

    let package_spec = &args[2];
    let version = &args[3];

    if !validate_package_spec(package_spec) {
        return Err(BotfileError::BadFormat);
    }

    let botfile_path = paths::full_botfile_path();
    if !Path::new(&botfile_path).exists() {
        return Err(BotfileError::MissingBotfile);
    }

    let content = match fs::read_to_string(&botfile_path) {
        Ok(c) => c,
        Err(_e) => return Err(BotfileError::CouldNotReadBotfile)
    };

    let new_content = if content.contains(package_spec) {
        eprintln!("⚠ Warning: {} is already in Botfile. Updating version...", package_spec);
        update_dependency(&content, package_spec, version)
    } else {
        add_dependency(&content, package_spec, version)
    };

    match fs::write(&botfile_path, new_content) {
        Ok(_) => (),
        Err(_) => return Err(BotfileError::FailedToWriteBotfileContent)
    }

    if content.contains(package_spec) {
        println!("✓ Updated {} to {}", package_spec, version);
    } else {
        println!("✓ Added {} {} to Botfile", package_spec, version);
    }

    Ok(())
}

pub fn install(args: Vec<String>) {
    let custom_botfile = !args.is_empty();
    let botfile_path = if custom_botfile { args[0].clone() } else { paths::full_botfile_path() };

    if !Path::new(&botfile_path).exists() {
        if custom_botfile {
            eprint!("Botfile at specified path {} not found!", botfile_path)
        } else {
            eprintln!("✗ Error: Botfile not found in current directory");
            eprintln!("  Run 'bot init' to create one");
        }
        return;
    }

    let content = match fs::read_to_string(&botfile_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("✗ Error reading Botfile: {}", e);
            return;
        }
    };

    let packages = parse_dependencies(&content);
    ensure_cache_directory();
    ensure_addons_directory();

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
}
