use clap::Parser;

mod botfile;
mod cli;
mod github;
mod godot_addons;
mod godot_project;
mod godot_version;
mod ini_parser;
mod logger;
mod manual;
mod package;
mod paths;
mod upgrade;
mod user;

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
    logger::init_ascii_mode(cli.ascii);

    upgrade::check_for_updates_on_startup();

    match cli.command.call() {
        Ok(_) => (),
        Err(err) => {
            cli::fail(err);
            std::process::exit(1);
        }
    }
}
