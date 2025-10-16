use std::fs;
use std::path::Path;

pub fn help() {
  println!("\n📚 GODOBOT - Goes and does things for your Godot projects. Good little bot!\n");
  println!("USAGE:");
  println!("  bot <command> [options]\n");
  println!("COMMANDS:");
  println!("  init                    Create a new Botfile in the current directory");
  println!("  add <pkg> <ver>         Add a dependency (e.g., bot add author/project v1.0.0)");
  println!("  install                 Download and install all dependencies from Botfile");
  println!("  clean                   Clear the global package cache (~/.bot/cache)");
  println!("  config set <key> <val>  Set configuration (e.g., github-token)");
  println!("  config get <key>        Get configuration value");
  println!("  install-completions     Install man page and shell completions\n");
  println!("EXAMPLES:");
  println!("  bot init");
  println!("  bot add dialogic-godot/dialogic v2.0");
  println!("  bot install");
  println!("  bot config set github-token ghp_xxxxxxxxxxxx");
  println!("  bot config get github-token");
  println!("  GITHUB_TOKEN=ghp_xxx bot install  # Use env var instead");
  println!("  sudo bot install-completions      # Install man page");
  println!("  bot clean\n");
}

pub fn install_completions() {
    // Embedded man page content
    const MAN_PAGE: &str = include_str!("../bot.1");

    let man_dir = "/usr/local/share/man/man1";
    let man_path = format!("{}/bot.1", man_dir);

    println!("Installing man page...");

    // Check if we have write permissions
    if !Path::new(man_dir).exists() {
        match fs::create_dir_all(man_dir) {
            Ok(_) => {},
            Err(e) => {
                eprintln!("✗ Error: Cannot create directory {}", man_dir);
                eprintln!("  {}", e);
                eprintln!("  Try running with sudo: sudo bot install-completions");
                return;
            }
        }
    }

    // Write man page
    match fs::write(&man_path, MAN_PAGE) {
        Ok(_) => {
            println!("✓ Man page installed to {}", man_path);

            // Update man database
            println!("Updating man database...");
            let output = std::process::Command::new("mandb")
                .output();

            match output {
                Ok(result) => {
                    if result.status.success() {
                        println!("✓ Man database updated");
                    } else {
                        println!("⚠ Warning: mandb command failed (this is usually okay)");
                    }
                }
                Err(_) => {
                    println!("⚠ Warning: Could not run mandb (this is usually okay)");
                }
            }

            println!("\n✓ Installation complete!");
            println!("  Try: man bot");
        }
        Err(e) => {
            eprintln!("✗ Error: Cannot write to {}", man_path);
            eprintln!("  {}", e);
            eprintln!("  Try running with sudo: sudo bot install-completions");
        }
    }
}
