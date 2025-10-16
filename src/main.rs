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

fn parse_args <T: Iterator>(_a: T) -> std::result::Result<Vec<String>, CLIParseError> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        return Err(CLIParseError::NoArgument);
    }

    Ok(args)
}

fn main() {
    print_banner();

    let args = parse_args(env::args())
        .unwrap_or_else(|err| {
            match err {
                CLIParseError::NoArgument => {
                    eprintln!("✗ Error: No command provided\n");
                    manual::help();
                    std::process::exit(1);
                }
                CLIParseError::CommandNotFound => {
                    eprintln!("✗ Error: Unknown command\n");
                    manual::help();
                    std::process::exit(1);
                }
            }
        });

    let command = Commands::from_str(&args[1])
        .unwrap_or_else(|_err| {
            eprintln!("✗ Error: Unknown command '{}'\n", &args[1]);
            manual::help();
            std::process::exit(1);
        });

    match command {
        Commands::Init => botfile::init(),
        Commands::Add => botfile::add(),
        Commands::Install => botfile::install(),
        Commands::Clean => user::clean(),
        Commands::Config => user::configure(),
        Commands::Help => manual::help(),
        Commands::InstallCompletions => manual::install_completions()
    }
}
