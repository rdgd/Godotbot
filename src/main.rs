use std::env;
mod botfile;
mod paths;
mod package;
mod user;
mod manual;

#[derive(Debug)]
enum Commands {
    Init,
    Install,
    Add,
    Clean,
    Help,
    Config,
    InstallCompletions
}

#[derive(Debug)]
enum CLIParseError {
    CommandNotFound,
    NoArgument
}

impl CLIParseError {
    fn message(&self) -> &str {
        match self {
            Self::CommandNotFound =>  "✗ Error: Unknown command",
            Self::NoArgument => "✗ Error: No command provided"
        }
    }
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

    fn call(&self, args: Vec<String>) {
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

fn print_banner() {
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

fn parse_args(args: Vec<String>) -> std::result::Result<(Commands, Vec<String>), CLIParseError> {
    if args.len() == 1 { return Err(CLIParseError::NoArgument); } 
    match Commands::from_str(&args[1]) {
        Ok(command) => Ok((command, args[2..].to_vec())),
        Err(e) => Err(e)
    }
}

fn fail (e: CLIParseError) {
    eprintln!("Error: {:?} \n {}", e, e.message()); 
    manual::help();
}

fn main() {
    print_banner();

    let (command, args) = parse_args(env::args().collect())
        .unwrap_or_else(|err| {
            fail(err);
            std::process::exit(1)
        });

    command.call(args);
}
