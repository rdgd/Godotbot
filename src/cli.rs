use crate::manual;
use crate::user;
use crate::botfile;
use crate::traits;

#[derive(Debug)]
pub enum CLIParseError {
    CommandNotFound,
    FailedToCreateBotfile,
    FailedToWriteBotfileContent,
    MissingBotfile,
    NoAddArgument,
    BadFormat,
    NoArgument
}

impl traits::Explain for CLIParseError {
    fn message(&self) -> &str {
        match self {
            Self::MissingBotfile => "✗ Error: Botfile not found. Run 'bot init' first.",
            Self::NoAddArgument => "✗ Error: 'add' command requires two arguments: <author/project> <version>
                \nUsage: bot add author/project v1.0.0",
            Self::FailedToWriteBotfileContent => "✗ Error: Couldn't write to Botfile",
            Self::FailedToCreateBotfile => "✗ Error: Couldn't create Botfile",
            Self::BadFormat => "✗ Error: Package must be in format 'author/project'",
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

    pub fn call<E: traits::Explain>(&self, args: Vec<String>) {
        // TODO: Finish returning results from these functions
        match self {
            Commands::Init => botfile::init(),
            Commands::Config => user::configure(args),
            Commands::Add => { botfile::add(args); Ok(()) },
            Commands::Install => { botfile::install(args); Ok(()) },
            Commands::Clean => { user::clean(); Ok(()) },
            Commands::Help => { manual::help(); Ok(()) },
            Commands::InstallCompletions => {manual::install_completions(); Ok(()) }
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

pub fn fail <E: std::fmt::Debug + traits::Explain> (e: E) {
    eprintln!("Error: {:?} \n {}", e, e.message()); 
    manual::help();
}


