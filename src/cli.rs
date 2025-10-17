use crate::manual;
use crate::user;
use crate::botfile;

#[derive(Debug)]
pub enum CLIParseError {
    CommandNotFound,
    NoArgument
}

#[derive(Debug)]
pub enum CLIError {
    Parse(CLIParseError),
    Botfile(botfile::BotfileError),
    Config(user::ConfigError),
    User(user::UserError),
    Manual(manual::ManualError),
}

impl std::fmt::Display for CLIError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CLIError::Parse(e) => write!(f, "{}", e),
            CLIError::Botfile(e) => write!(f, "{}", e),
            CLIError::Config(e) => write!(f, "{}", e),
            CLIError::User(e) => write!(f, "{}", e),
            CLIError::Manual(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for CLIError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CLIError::Parse(e) => Some(e),
            CLIError::Botfile(e) => Some(e),
            CLIError::Config(e) => Some(e),
            CLIError::User(e) => Some(e),
            CLIError::Manual(e) => Some(e),
        }
    }
}

impl From<CLIParseError> for CLIError {
    fn from(err: CLIParseError) -> Self {
        CLIError::Parse(err)
    }
}

impl From<botfile::BotfileError> for CLIError {
    fn from(err: botfile::BotfileError) -> Self {
        CLIError::Botfile(err)
    }
}

impl From<user::ConfigError> for CLIError {
    fn from(err: user::ConfigError) -> Self {
        CLIError::Config(err)
    }
}

impl From<user::UserError> for CLIError {
    fn from(err: user::UserError) -> Self {
        CLIError::User(err)
    }
}

impl From<manual::ManualError> for CLIError {
    fn from(err: manual::ManualError) -> Self {
        CLIError::Manual(err)
    }
}

impl std::fmt::Display for CLIParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CommandNotFound => write!(f, "Unknown command"),
            Self::NoArgument => write!(f, "No command provided")
        }
    }
}

impl std::error::Error for CLIParseError {}

#[derive(Debug)]
pub enum Commands {
    Init,
    Install,
    Add,
    Clean,
    Help,
    Config,
    InstallCompletions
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
    match Commands::from_str(&args[1]) {
        Ok(command) => Ok((command, args[2..].to_vec())),
        Err(e) => Err(e)
    }
}

pub fn fail<E: std::fmt::Display>(e: E) {
    eprintln!("✗ Error: {}", e);
    manual::help();
}


