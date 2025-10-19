use crate::manual;
use crate::user;
use crate::botfile;
use crate::upgrade;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CLIParseError {
    #[error("Unknown command")]
    CommandNotFound,

    #[error("No command provided")]
    NoArgument,
}

#[derive(Debug, Error)]
pub enum CLIError {
    #[error(transparent)]
    Parse(#[from] CLIParseError),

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

#[derive(Debug)]
pub enum Commands {
    Init,
    Install,
    Add,
    Clean,
    Help,
    Config,
    InstallCompletions,
    List,
    Remove,
    Verify,
    Outdated,
    Update,
    Upgrade,
}

impl Commands {
    fn from_str(st: &str) -> Result<Self, CLIParseError> {
        match st {
            "init" => Ok(Commands::Init),
            "install" => Ok(Commands::Install),
            "add" => Ok(Commands::Add),
            "clean" => Ok(Commands::Clean),
            "config" => Ok(Commands::Config),
            "help" => Ok(Commands::Help),
            "install-completions" => Ok(Commands::InstallCompletions),
            "list" => Ok(Commands::List),
            "remove" => Ok(Commands::Remove),
            "verify" => Ok(Commands::Verify),
            "outdated" => Ok(Commands::Outdated),
            "update" => Ok(Commands::Update),
            "upgrade" => Ok(Commands::Upgrade),
            _ => Err(CLIParseError::CommandNotFound)
        }
    }

    pub fn call(&self, args: Vec<String>) -> Result<(), CLIError> {
        match self {
            Commands::Init => botfile::init()?,
            Commands::Config => user::configure(args)?,
            Commands::Add => botfile::add(args)?,
            Commands::Install => botfile::install(args)?,
            Commands::Clean => user::clean()?,
            Commands::Help => { manual::help(); },
            Commands::InstallCompletions => manual::install_completions()?,
            Commands::List => botfile::list()?,
            Commands::Remove => botfile::remove(args)?,
            Commands::Verify => botfile::verify()?,
            Commands::Outdated => botfile::outdated()?,
            Commands::Update => botfile::update(args)?,
            Commands::Upgrade => upgrade::perform_update(true)?,
        }
        Ok(())
    }
}

pub fn print_banner() {
    println!(r#"
 ________  ________  ________  ________  ________  ________  _________   
|\   ____\|\   __  \|\   ___ \|\   __  \|\   __  \|\   __  \|\___   ___\ 
\ \  \___|\ \  \|\  \ \  \_|\ \ \  \|\  \ \  \|\ /\ \  \|\  \|___ \  \_| 
 \ \  \  __\ \  \\\  \ \  \ \\ \ \  \\\  \ \   __  \ \  \\\  \   \ \  \  
  \ \  \|\  \ \  \\\  \ \  \_\\ \ \  \\\  \ \  \|\  \ \  \\\  \   \ \  \ 
   \ \_______\ \_______\ \_______\ \_______\ \_______\ \_______\   \ \__\
    \|_______|\|_______|\|_______|\|_______|\|_______|\|_______|    \|__|
                                                                                                                     "#);
}

pub fn parse_args(args: Vec<String>) -> std::result::Result<(Commands, Vec<String>), CLIParseError> {
    if args.len() == 1 { return Err(CLIParseError::NoArgument); }

    let mut log_level = crate::logger::LogLevel::Normal;
    let mut idx = 1;

    while idx < args.len() {
        match args[idx].as_str() {
            "--verbose" | "-v" => {
                log_level = crate::logger::LogLevel::Verbose;
                idx += 1;
            }
            "--quiet" | "-q" => {
                log_level = crate::logger::LogLevel::Quiet;
                idx += 1;
            }
            _ => break,
        }
    }

    crate::logger::init(log_level);

    if idx >= args.len() {
        return Err(CLIParseError::NoArgument);
    }

    match Commands::from_str(&args[idx]) {
        Ok(cmd) => Ok((cmd, args[idx + 1..].to_vec())),
        Err(e) => Err(e)
    }
}

pub fn fail<E: std::fmt::Display>(e: E) {
    crate::logger::error(&format!("{}", e));
    manual::help();
}


