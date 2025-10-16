use crate::manual;
use crate::user;
use crate::botfile;

#[derive(Debug)]
pub enum CLIParseError {
    CommandNotFound,
    NoArgument
}

impl CLIParseError {
    pub fn message(&self) -> &str {
        match self {
            Self::CommandNotFound =>  "✗ Error: Unknown command",
            Self::NoArgument => "✗ Error: No command provided"
        }
    }
}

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

    pub fn call(&self, args: Vec<String>) {
        match self {
            Commands::Init => botfile::init(),
            Commands::Add => botfile::add(args),
            Commands::Install => botfile::install(args),
            Commands::Clean => user::clean(),
            Commands::Config => user::configure(args),
            Commands::Help => manual::help(),
            Commands::InstallCompletions => manual::install_completions()
        }

        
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

pub fn fail (e: CLIParseError) {
    eprintln!("Error: {:?} \n {}", e, e.message()); 
    manual::help();
}


