use std::fs;
use std::env;
use crate::paths;
use std::path::Path;
use std::io;
use crate::cli;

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

pub fn read_config() -> std::collections::HashMap<String, String> {
    let config_path = paths::mk_config_path();

    if !Path::new(&config_path).exists() {
        return std::collections::HashMap::new();
    }

    let content = match fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(_) => return std::collections::HashMap::new(),
    };

    let mut config = std::collections::HashMap::new();
    for line in content.lines() {
        if let Some((key, value)) = line.split_once('=') {
            config.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    config
}

pub fn write_config(config: &std::collections::HashMap<String, String>) -> io::Result<()> {
    let config_path = paths::mk_config_path();
    let bot_dir = Path::new(&config_path).parent().unwrap();

    // Ensure .bot directory exists
    if !bot_dir.exists() {
        fs::create_dir_all(bot_dir)?;
    }

    let mut content = String::new();
    for (key, value) in config {
        content.push_str(&format!("{}={}\n", key, value));
    }

    fs::write(&config_path, content)?;
    Ok(())
}

pub fn get_github_token() -> Option<String> {
    // First check environment variable
    if let Ok(token) = env::var("GITHUB_TOKEN") {
        return Some(token);
    }

    // Then check config file
    let config = read_config();
    config.get("github-token").cloned()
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

fn config_set(key: &str, value: &str) {
    let mut cfg = read_config();
    cfg.insert(key.to_string(), value.to_string());

    match write_config(&cfg) {
        Ok(_) => {
            if key == "github-token" {
                println!("✓ GitHub token configured");
                println!("  You can now install from private repositories");
            } else {
                println!("✓ Set {} = {}", key, value);
            }
        }
        Err(e) => {
            eprintln!("✗ Failed to write config: {}", e);
        }
    }
}

fn config_get(key: &str) {
    let cfg = read_config();

    if let Some(value) = cfg.get(key) {
        let display_value = mask_sensitive_value(key, value);
        println!("{} = {}", key, display_value);
    } else {
        println!("{} is not set", key);
    }
}

pub fn configure(args: Vec<String>) -> Result<(), cli::CLIParseError> {
    if args.len() < 3 {
        eprintln!("✗ Error: 'config' command requires a subcommand");
        eprintln!("  Usage: bot config set <key> <value>");
        return Err(cli::CLIParseError::NoArgument);
    }

    let subcommand = match ConfigSubcommand::from_str(&args[2]) {
        Ok(cmd) => cmd,
        Err(e) => {
            eprintln!("✗ Error: Unknown config subcommand '{}'", &args[2]);
            eprintln!("  Available: set, get");
            return Err(e);
        }
    };

    match subcommand {
        ConfigSubcommand::Set => {
            if args.len() < 5 {
                eprintln!("✗ Error: 'config set' requires key and value");
                eprintln!("  Usage: bot config set github-token ghp_xxxxxxxxxxxx");
                return Err(cli::CLIParseError::NoArgument);
            }
            config_set(&args[3], &args[4]);
            Ok(())
        }
        ConfigSubcommand::Get => {
            if args.len() < 4 {
                eprintln!("✗ Error: 'config get' requires a key");
                eprintln!("  Usage: bot config get github-token");
                return Err(cli::CLIParseError::NoArgument);
            }
            config_get(&args[3]);
            Ok(())
        }
    }
}

pub fn clean() {
    let cache_path_str = paths::mk_cache_path();
    let cache_path = Path::new(&cache_path_str);

    if !cache_path.exists() {
        println!("Cache directory doesn't exist. Nothing to clean!");
        return;
    }

    println!("Cleaning cache at {}...", cache_path.display());

    match fs::remove_dir_all(cache_path) {
        Ok(_) => println!("✓ Cache cleared successfully!"),
        Err(e) => eprintln!("✗ Failed to clear cache: {}", e),
    }
}
