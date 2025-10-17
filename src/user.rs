use std::fs;
use std::env;
use crate::paths;
use std::path::Path;
use std::io;
use crate::cli;

#[derive(Debug)]
pub enum UserError {
    IoError { context: String, source: io::Error },
    Path(crate::paths::PathError),
    CouldNotReadConfig { path: String, source: io::Error },
    CouldNotWriteConfig { path: String, source: io::Error },
    CouldNotCreateDirectory { path: String, source: io::Error },
    CouldNotDeleteCache { path: String, source: io::Error },
}

impl std::fmt::Display for UserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IoError { context, source } => write!(f, "{}: {}", context, source),
            Self::Path(e) => write!(f, "{}", e),
            Self::CouldNotReadConfig { path, source } =>
                write!(f, "Failed to read config file at '{}': {}", path, source),
            Self::CouldNotWriteConfig { path, source } =>
                write!(f, "Failed to write config file at '{}': {}", path, source),
            Self::CouldNotCreateDirectory { path, source } =>
                write!(f, "Failed to create directory '{}': {}", path, source),
            Self::CouldNotDeleteCache { path, source } =>
                write!(f, "Failed to delete cache directory '{}': {}", path, source),
        }
    }
}

impl std::error::Error for UserError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError { source, .. } => Some(source),
            Self::Path(e) => Some(e),
            Self::CouldNotReadConfig { source, .. } => Some(source),
            Self::CouldNotWriteConfig { source, .. } => Some(source),
            Self::CouldNotCreateDirectory { source, .. } => Some(source),
            Self::CouldNotDeleteCache { source, .. } => Some(source),
        }
    }
}

impl From<crate::paths::PathError> for UserError {
    fn from(err: crate::paths::PathError) -> Self {
        UserError::Path(err)
    }
}

#[derive(Debug)]
enum ConfigSubcommand {
    Set,
    Get,
}

impl ConfigSubcommand {
    fn from_str(s: &str) -> Result<Self, cli::CLIParseError> {
        match s {
            "set" => Ok(ConfigSubcommand::Set),
            "get" => Ok(ConfigSubcommand::Get),
            _ => Err(cli::CLIParseError::CommandNotFound) 
        }
    }
}

pub fn read_config() -> Result<std::collections::HashMap<String, String>, UserError> {
    let config_path = paths::mk_config_path()?;

    if !Path::new(&config_path).exists() {
        return Ok(std::collections::HashMap::new());
    }

    let content = fs::read_to_string(&config_path)
        .map_err(|e| UserError::CouldNotReadConfig {
            path: config_path.clone(),
            source: e,
        })?;

    let mut config = std::collections::HashMap::new();
    for line in content.lines() {
        if let Some((key, value)) = line.split_once('=') {
            config.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    Ok(config)
}

pub fn write_config(config: &std::collections::HashMap<String, String>) -> Result<(), UserError> {
    let config_path = paths::mk_config_path()?;
    let bot_dir = Path::new(&config_path).parent()
        .ok_or_else(|| UserError::IoError {
            context: "Cannot determine parent directory for config".to_string(),
            source: io::Error::new(io::ErrorKind::NotFound, "No parent directory"),
        })?;

    // Ensure .bot directory exists
    if !bot_dir.exists() {
        let bot_dir_str = bot_dir.display().to_string();
        fs::create_dir_all(bot_dir).map_err(|e| UserError::CouldNotCreateDirectory {
            path: bot_dir_str,
            source: e,
        })?;
    }

    let mut content = String::new();
    for (key, value) in config {
        content.push_str(&format!("{}={}\n", key, value));
    }

    fs::write(&config_path, content)
        .map_err(|e| UserError::CouldNotWriteConfig {
            path: config_path.clone(),
            source: e,
        })?;
    Ok(())
}

pub fn get_github_token() -> Result<Option<String>, UserError> {
    // First check environment variable
    if let Ok(token) = env::var("GITHUB_TOKEN") {
        return Ok(Some(token));
    }

    // Then check config file
    let config = read_config()?;
    Ok(config.get("github-token").cloned())
}

fn mask_sensitive_value(key: &str, value: &str) -> String {
    if key == "github-token" {
        if value.len() > 8 {
            format!("{}...{}", &value[..4], &value[value.len()-4..])
        } else {
            "***".to_string()
        }
    } else {
        value.to_string()
    }
}

fn config_set(key: &str, value: &str) -> Result<(), UserError> {
    let mut cfg = read_config()?;
    cfg.insert(key.to_string(), value.to_string());
    write_config(&cfg)?;

    if key == "github-token" {
        println!("✓ GitHub token configured");
        println!("  You can now install from private repositories");
    } else {
        println!("✓ Set {} = {}", key, value);
    }
    Ok(())
}

fn config_get(key: &str) -> Result<(), UserError> {
    let cfg = read_config()?;

    if let Some(value) = cfg.get(key) {
        let display_value = mask_sensitive_value(key, value);
        println!("{} = {}", key, display_value);
    } else {
        println!("{} is not set", key);
    }
    Ok(())
}

#[derive(Debug)]
pub enum ConfigError {
    NoSubcommand,
    UnknownSubcommand(String),
    MissingArguments,
    User(UserError),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSubcommand => write!(f, "'config' command requires a subcommand\n  Usage: bot config set <key> <value>"),
            Self::UnknownSubcommand(s) => write!(f, "Unknown config subcommand '{}'\n  Available: set, get", s),
            Self::MissingArguments => write!(f, "Missing required arguments"),
            Self::User(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::User(e) => Some(e),
            _ => None,
        }
    }
}

impl From<UserError> for ConfigError {
    fn from(err: UserError) -> Self {
        ConfigError::User(err)
    }
}

pub fn configure(args: Vec<String>) -> Result<(), ConfigError> {
    if args.is_empty() {
        return Err(ConfigError::NoSubcommand);
    }

    let subcommand = ConfigSubcommand::from_str(&args[0])
        .map_err(|_| ConfigError::UnknownSubcommand(args[0].clone()))?;

    match subcommand {
        ConfigSubcommand::Set => {
            if args.len() < 3 {
                eprintln!("  Usage: bot config set github-token ghp_xxxxxxxxxxxx");
                return Err(ConfigError::MissingArguments);
            }
            config_set(&args[1], &args[2])?;
            Ok(())
        }
        ConfigSubcommand::Get => {
            if args.len() < 2 {
                eprintln!("  Usage: bot config get github-token");
                return Err(ConfigError::MissingArguments);
            }
            config_get(&args[1])?;
            Ok(())
        }
    }
}

pub fn clean() -> Result<(), UserError> {
    let cache_path_str = paths::mk_cache_path()?;
    let cache_path = Path::new(&cache_path_str);

    if !cache_path.exists() {
        println!("Cache directory doesn't exist. Nothing to clean!");
        return Ok(());
    }

    println!("Cleaning cache at {}...", cache_path.display());
    fs::remove_dir_all(cache_path).map_err(|e| UserError::CouldNotDeleteCache {
        path: cache_path_str.clone(),
        source: e,
    })?;
    println!("✓ Cache cleared successfully!");
    Ok(())
}
