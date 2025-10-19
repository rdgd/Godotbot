use std::fs;
use std::path::Path;
use std::io;

#[derive(Debug)]
pub enum ManualError {
    CouldNotCreateDirectory { path: String, source: io::Error },
    CouldNotWriteManPage { path: String, source: io::Error },
    PermissionDenied { path: String },
}

impl std::fmt::Display for ManualError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CouldNotCreateDirectory { path, source } =>
                write!(f, "Cannot create directory '{}': {}. Try running with sudo: sudo bot install-completions", path, source),
            Self::CouldNotWriteManPage { path, source } =>
                write!(f, "Cannot write to '{}': {}. Try running with sudo: sudo bot install-completions", path, source),
            Self::PermissionDenied { path } =>
                write!(f, "Permission denied when accessing '{}'. Try running with sudo: sudo bot install-completions", path),
        }
    }
}

impl std::error::Error for ManualError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CouldNotCreateDirectory { source, .. } => Some(source),
            Self::CouldNotWriteManPage { source, .. } => Some(source),
            Self::PermissionDenied { .. } => None,
        }
    }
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
    // Embedded man page content
    const MAN_PAGE: &str = include_str!("../docs/bot.1");

    let man_dir = "/usr/local/share/man/man1";
    let man_path = format!("{}/bot.1", man_dir);

    println!("Installing man page...");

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
    println!("✓ Man page installed to {}", man_path);

    // Update man database
    println!("Updating man database...");
    let output = std::process::Command::new("mandb").output();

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
    Ok(())
}
