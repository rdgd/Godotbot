use std::env;
use std::fs;
use std::io::Write;

#[derive(Debug)]
enum Commands {
    Init,
    Install,
    Add
}

#[derive(Debug)]
enum CLIParseError {
    CommandNotFound,
    NoArgument
}

impl Commands {
    fn from_str(s: &str) -> Result<Self, CLIParseError> {
        match s {
            "init" => Ok(Commands::Init),
            "install" => Ok(Commands::Install),
            "add" => Ok(Commands::Add),
            _ => Err(CLIParseError::CommandNotFound)
        }
    }
}

fn help() -> String {
  "You must pass an argument".to_string()
}

fn parse_args <T: Iterator>(a: T) -> std::result::Result<Vec<String>, CLIParseError> {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        return Err(CLIParseError::NoArgument);
    }

    Ok(args)
}

fn init() {
   let f = fs::exists(format!("{}/bot.toml", env::current_dir().unwrap().display())).unwrap();
   if f {
       println!("bot.toml file already detected. no need to create another. goodbye!");
   } else {
       println!("NOT DETECTED. need to create the file");
       let content = "[deps]";
       let mut file = fs::File::create("bot.toml")
           .expect("Something went wrong creating the bot.toml file");
       file.write_all(content.as_bytes()).expect("couldn't write to the created file")
   }
}

fn install() {}
fn add() {}

fn main() {
    let args = parse_args(env::args())
        .unwrap_or_else(|err| {
            panic!("{:?} \n\r {}", err, help());
        });

    let command = Commands::from_str(&args[1])
        .unwrap_or_else(|err| {
            panic!("{:?} \n\r {}", err, help()); 
        });
    
    match command {
        Commands::Init => init(),
        Commands::Install => install(),
        Commands::Add => add(),
    }
    println!("Hello, world! {:?}", command);
}
