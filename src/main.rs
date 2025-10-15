use std::env;

#[derive(Debug)]
enum Commands {
    Init,
    Install,
    Add,
    NotFound
}

impl Commands {
    fn from_str(s: &str) -> Self {
        match s {
            "init" => Commands::Init,
            "install" => Commands::Install,
            "add" => Commands::Add,
            _ => Commands::NotFound
        }
    }
}

fn help() -> String {
  "You must pass an argument".to_string()
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() == 1 {
        panic!("Something went wrong... {}", help());
    }
    let command = Commands::from_str(&args[1]);
    
    println!("{:?}", args[0].as_str());
    println!("Hello, world! {:?}", command);
}
