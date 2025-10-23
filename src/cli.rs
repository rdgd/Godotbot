use crate::botfile;
use crate::manual;
use crate::upgrade;
use crate::user;
use clap::{Parser, Subcommand};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CLIError {
    #[error(transparent)]
    Botfile(#[from] botfile::BotfileError),

    #[error(transparent)]
    Config(#[from] user::ConfigError),

    #[error(transparent)]
    User(#[from] user::UserError),

    #[error(transparent)]
    Manual(#[from] manual::ManualError),

    #[error(transparent)]
    Upgrade(#[from] upgrade::UpdateError),
}

#[derive(Parser)]
#[command(name = "bot")]
#[command(about = "GODOBOT - Goes and does things for your Godot projects. Good little bot!", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Show detailed output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Show only errors
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Use ASCII characters instead of Unicode symbols for output
    #[arg(long, global = true)]
    pub ascii: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new Botfile in the current directory
    Init {
        /// Project name (optional)
        name: Option<String>,
        /// Godot version (e.g., 4.5.1, 4.3, 3.5) - defaults to 4.5.1
        #[arg(long)]
        godot_version: Option<String>,
    },

    /// Add a dependency (e.g., bot add author/project v1.0.0)
    Add {
        /// Package name (author/project or path:../local-addon)
        package: String,
        /// Version (e.g., v1.0.0)
        version: String,
    },

    /// Remove a dependency from Botfile
    Remove {
        /// Package name to remove
        package: String,
        /// Keep installed files (don't delete)
        #[arg(long)]
        keep: bool,
    },

    /// Download and install all dependencies from Botfile
    Install,

    /// Show all dependencies and their installation status
    List,

    /// Verify that all dependencies are valid and accessible
    Verify,

    /// Check for newer versions of dependencies
    Outdated,

    /// Update dependencies to latest versions
    Update {
        /// Specific packages to update (updates all if not specified)
        packages: Vec<String>,
    },

    /// Upgrade bot to the latest version
    Upgrade,

    /// Clear the global package cache (~/.bot/cache)
    Clean,

    /// Manage configuration
    Config {
        /// Action (set or get)
        action: String,
        /// Key (e.g., github-token)
        key: String,
        /// Value (for set action)
        value: Option<String>,
    },

    /// Install shell completions and man page
    InstallCompletions {
        /// Shell to generate completions for (bash, zsh, fish, powershell, elvish)
        #[arg(long)]
        shell: Option<String>,
    },
}

impl Commands {
    pub fn call(&self) -> Result<(), CLIError> {
        match self {
            Commands::Init {
                name,
                godot_version,
            } => {
                let args = name.as_ref().map(|n| vec![n.clone()]).unwrap_or_default();
                botfile::init(args, godot_version.as_deref())?
            }
            Commands::Config { action, key, value } => {
                let mut args = vec![action.clone(), key.clone()];
                if let Some(v) = value {
                    args.push(v.clone());
                }
                user::configure(args)?
            }
            Commands::Add { package, version } => {
                botfile::add(vec![package.clone(), version.clone()])?
            }
            Commands::Install => botfile::install(vec![])?,
            Commands::Clean => user::clean()?,
            Commands::InstallCompletions { shell } => {
                manual::install_completions(shell.as_deref())?
            }
            Commands::List => botfile::list()?,
            Commands::Remove { package, keep } => {
                let mut args = vec![package.clone()];
                if *keep {
                    args.push("--keep".to_string());
                }
                botfile::remove(args)?
            }
            Commands::Verify => botfile::verify()?,
            Commands::Outdated => botfile::outdated()?,
            Commands::Update { packages } => botfile::update(packages.clone())?,
            Commands::Upgrade => upgrade::perform_update(true)?,
        }
        Ok(())
    }
}

pub fn print_banner() {
    println!(
        r#"
 ________  ________  ________  ________  ________  ________  _________   
|\   ____\|\   __  \|\   ___ \|\   __  \|\   __  \|\   __  \|\___   ___\ 
\ \  \___|\ \  \|\  \ \  \_|\ \ \  \|\  \ \  \|\ /\ \  \|\  \|___ \  \_| 
 \ \  \  __\ \  \\\  \ \  \ \\ \ \  \\\  \ \   __  \ \  \\\  \   \ \  \  
  \ \  \|\  \ \  \\\  \ \  \_\\ \ \  \\\  \ \  \|\  \ \  \\\  \   \ \  \ 
   \ \_______\ \_______\ \_______\ \_______\ \_______\ \_______\   \ \__\
    \|_______|\|_______|\|_______|\|_______|\|_______|\|_______|    \|__|
                                                                                                                     "#
    );
}

pub fn fail<E: std::fmt::Display>(e: E) {
    crate::logger::error(&format!("{}", e));
    eprintln!("\nRun 'bot --help' for usage information.");
}
