use clap::Parser;

mod botfile;
mod paths;
mod package;
mod user;
mod manual;
mod cli;
mod godot_addons;
mod godot_project;
mod logger;
mod github;
mod upgrade;
mod ini_parser;

fn main() {
    cli::print_banner();

    let cli = cli::Cli::parse();

    // Initialize logger based on flags
    let log_level = if cli.verbose {
        logger::LogLevel::Verbose
    } else if cli.quiet {
        logger::LogLevel::Quiet
    } else {
        logger::LogLevel::Normal
    };
    logger::init(log_level);

    upgrade::check_for_updates_on_startup();

    match cli.command.call() {
        Ok(_) => (),
        Err(err) => {
            cli::fail(err);
            std::process::exit(1);
        }
    }
}
