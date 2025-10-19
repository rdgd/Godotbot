use std::fs;
use std::path::Path;
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ManualError {
    #[error("Cannot create directory '{path}': {source}. Try running with sudo: sudo bot install-completions")]
    CouldNotCreateDirectory {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error("Cannot write to '{path}': {source}. Try running with sudo: sudo bot install-completions")]
    CouldNotWriteManPage {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error("Permission denied when accessing '{path}'. Try running with sudo: sudo bot install-completions")]
    PermissionDenied { path: String },
}

pub fn help() {
  println!("\n📚 GODOBOT - Goes and does things for your Godot projects. Good little bot!\n");
  println!("USAGE:");
  println!("  bot [--verbose|-v] [--quiet|-q] <command> [options]\n");
  println!("COMMANDS:");
  println!("  init                    Create a new Botfile in the current directory");
  println!("  add <pkg> <ver>         Add a dependency (e.g., bot add author/project v1.0.0)");
  println!("  remove <pkg> [--keep]   Remove a dependency from Botfile (--keep preserves files)");
  println!("  install                 Download and install all dependencies from Botfile");
  println!("  list                    Show all dependencies and their installation status");
  println!("  verify                  Verify that all dependencies are valid and accessible");
  println!("  outdated                Check for newer versions of dependencies");
  println!("  update [pkg]            Update dependencies to latest versions");
  println!("  upgrade                 Upgrade bot to the latest version");
  println!("  clean                   Clear the global package cache (~/.bot/cache)");
  println!("  config set <key> <val>  Set configuration (e.g., github-token)");
  println!("  config get <key>        Get configuration value");
  println!("  install-completions     Install man page and shell completions\n");
  println!("FLAGS:");
  println!("  --verbose, -v           Show detailed output");
  println!("  --quiet, -q             Show only errors\n");
  println!("EXAMPLES:");
  println!("  bot init");
  println!("  bot add dialogic-godot/dialogic v2.0");
  println!("  bot add path:../my-local-addon \"local\"  # Add local path");
  println!("  bot install");
  println!("  bot list");
  println!("  bot outdated");
  println!("  bot update");
  println!("  bot upgrade                           # Update bot itself");
  println!("  bot remove dialogic-godot/dialogic");
  println!("  bot verify");
  println!("  bot --verbose install");
  println!("  bot config set github-token ghp_xxxxxxxxxxxx");
  println!("  bot config get github-token");
  println!("  GITHUB_TOKEN=ghp_xxx bot install  # Use env var instead");
  println!("  sudo bot install-completions      # Install man page");
  println!("  bot clean\n");
}

pub fn install_completions() -> Result<(), ManualError> {
    #[cfg(target_os = "windows")]
    {
        println!();
        crate::logger::info("Man pages are not supported on Windows.");
        crate::logger::info("For help, use: bot help");
        crate::logger::info("Full documentation: https://github.com/rdgd/bot");
        println!();
        return Ok(());
    }

    #[cfg(not(target_os = "windows"))]
    {
        // Embedded man page content
        const MAN_PAGE: &str = include_str!("../docs/bot.1");

        let man_dir = "/usr/local/share/man/man1";
        let man_path = format!("{}/bot.1", man_dir);

        crate::logger::info("Installing man page...");

        // Check if we have write permissions
        if !Path::new(man_dir).exists() {
            fs::create_dir_all(man_dir).map_err(|e| {
                if e.kind() == io::ErrorKind::PermissionDenied {
                    ManualError::PermissionDenied {
                        path: man_dir.to_string()
                    }
                } else {
                    ManualError::CouldNotCreateDirectory {
                        path: man_dir.to_string(),
                        source: e,
                    }
                }
            })?;
        }

        // Write man page
        fs::write(&man_path, MAN_PAGE).map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied {
                ManualError::PermissionDenied {
                    path: man_path.clone()
                }
            } else {
                ManualError::CouldNotWriteManPage {
                    path: man_path.clone(),
                    source: e,
                }
            }
        })?;
        crate::logger::success(&format!("Man page installed to {}", man_path));

        // Update man database
        crate::logger::info("Updating man database...");
        let output = std::process::Command::new("mandb").output();

        match output {
            Ok(result) => {
                if result.status.success() {
                    crate::logger::success("Man database updated");
                } else {
                    crate::logger::warning("mandb command failed (this is usually okay)");
                }
            }
            Err(_) => {
                crate::logger::warning("Could not run mandb (this is usually okay)");
            }
        }

        println!();
        crate::logger::success("Installation complete!");
        crate::logger::info("Try: man bot");
        Ok(())
    }
}
