use std::env;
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

    let (command, args) = cli::parse_args(env::args().collect())
        .unwrap_or_else(|err| {
            cli::fail(err);
            std::process::exit(1)
        });

    upgrade::check_for_updates_on_startup();

    match command.call(args) {
        Ok(_) => (),
        Err(err) => {
            cli::fail(err);
            std::process::exit(1);
        }
    }
}
