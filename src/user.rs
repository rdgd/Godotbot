use std::fs;
use std::env;
use crate::paths;
use std::path::Path;
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("{context}: {source}")]
    IoError {
        context: String,
        #[source]
        source: io::Error,
    },

    #[error(transparent)]
    Path(#[from] crate::paths::PathError),

    #[error("Failed to read config file at '{path}': {source}")]
    CouldNotReadConfig {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error("Failed to write config file at '{path}': {source}")]
    CouldNotWriteConfig {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error("Failed to create directory '{path}': {source}")]
    CouldNotCreateDirectory {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error("Failed to delete cache directory '{path}': {source}")]
    CouldNotDeleteCache {
        path: String,
        #[source]
        source: io::Error,
    },
}

#[derive(Debug)]
enum ConfigSubcommand {
    Set,
    Get,
}

impl ConfigSubcommand {
    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "set" => Ok(ConfigSubcommand::Set),
            "get" => Ok(ConfigSubcommand::Get),
            _ => Err(())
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
        crate::logger::success("GitHub token configured");
        crate::logger::info("You can now install from private repositories");
    } else {
        crate::logger::success(&format!("Set {} = {}", key, value));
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

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("'config' command requires a subcommand\n  Usage: bot config set <key> <value>")]
    NoSubcommand,

    #[error("Unknown config subcommand '{0}'\n  Available: set, get")]
    UnknownSubcommand(String),

    #[error("Missing required arguments")]
    MissingArguments,

    #[error(transparent)]
    User(#[from] UserError),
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
        crate::logger::info("Cache directory doesn't exist. Nothing to clean!");
        return Ok(());
    }

    crate::logger::info(&format!("Cleaning cache at {}...", cache_path.display()));
    fs::remove_dir_all(cache_path).map_err(|e| UserError::CouldNotDeleteCache {
        path: cache_path_str.clone(),
        source: e,
    })?;
    crate::logger::success("Cache cleared successfully!");
    Ok(())
}
