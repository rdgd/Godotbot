use clap::CommandFactory;
use clap_complete::{Shell, generate};
use std::fs;
use std::io;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ManualError {
    #[error(
        "Cannot create directory '{path}': {source}. Try running with sudo: sudo bot install-completions"
    )]
    CouldNotCreateDirectory {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error(
        "Cannot write to '{path}': {source}. Try running with sudo: sudo bot install-completions"
    )]
    CouldNotWriteManPage {
        path: String,
        #[source]
        source: io::Error,
    },

    #[error(
        "Permission denied when accessing '{path}'. Try running with sudo: sudo bot install-completions"
    )]
    PermissionDenied { path: String },

    #[error("Invalid shell: {0}. Valid options: bash, zsh, fish, powershell, elvish")]
    InvalidShell(String),
}

pub fn install_completions(shell: Option<&str>) -> Result<(), ManualError> {
    println!();

    // Install shell completions
    install_shell_completions(shell)?;

    // Install man page (Unix only)
    #[cfg(not(target_os = "windows"))]
    {
        install_man_page()?;
    }

    println!();
    crate::logger::success("Installation complete!");
    Ok(())
}

fn install_shell_completions(shell_str: Option<&str>) -> Result<(), ManualError> {
    let shell = match shell_str {
        Some(s) => parse_shell(s)?,
        None => detect_shell()?,
    };

    crate::logger::info(&format!("Generating {} completions...", shell_name(&shell)));

    let mut cmd = crate::cli::Cli::command();
    let mut buffer = Vec::new();
    generate(shell, &mut cmd, "bot", &mut buffer);

    let (comp_dir, comp_file) = get_completion_path(&shell)?;

    // Create completion directory if it doesn't exist
    if !Path::new(&comp_dir).exists() {
        fs::create_dir_all(&comp_dir).map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied {
                ManualError::PermissionDenied {
                    path: comp_dir.clone(),
                }
            } else {
                ManualError::CouldNotCreateDirectory {
                    path: comp_dir.clone(),
                    source: e,
                }
            }
        })?;
    }

    // Write completion file
    let comp_path = format!("{}/{}", comp_dir, comp_file);
    fs::write(&comp_path, buffer).map_err(|e| {
        if e.kind() == io::ErrorKind::PermissionDenied {
            ManualError::PermissionDenied {
                path: comp_path.clone(),
            }
        } else {
            ManualError::CouldNotWriteManPage {
                path: comp_path.clone(),
                source: e,
            }
        }
    })?;

    crate::logger::success(&format!("Completions installed to {}", comp_path));

    // Show instructions for enabling completions
    show_completion_instructions(&shell);

    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn install_man_page() -> Result<(), ManualError> {
    const MAN_PAGE: &str = include_str!("../docs/bot.1");

    let man_dir = "/usr/local/share/man/man1";
    let man_path = format!("{}/bot.1", man_dir);

    crate::logger::info("Installing man page...");

    if !Path::new(man_dir).exists() {
        fs::create_dir_all(man_dir).map_err(|e| {
            if e.kind() == io::ErrorKind::PermissionDenied {
                ManualError::PermissionDenied {
                    path: man_dir.to_string(),
                }
            } else {
                ManualError::CouldNotCreateDirectory {
                    path: man_dir.to_string(),
                    source: e,
                }
            }
        })?;
    }

    fs::write(&man_path, MAN_PAGE).map_err(|e| {
        if e.kind() == io::ErrorKind::PermissionDenied {
            ManualError::PermissionDenied {
                path: man_path.clone(),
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

    Ok(())
}

fn parse_shell(shell: &str) -> Result<Shell, ManualError> {
    match shell.to_lowercase().as_str() {
        "bash" => Ok(Shell::Bash),
        "zsh" => Ok(Shell::Zsh),
        "fish" => Ok(Shell::Fish),
        "powershell" | "pwsh" => Ok(Shell::PowerShell),
        "elvish" => Ok(Shell::Elvish),
        _ => Err(ManualError::InvalidShell(shell.to_string())),
    }
}

fn detect_shell() -> Result<Shell, ManualError> {
    // Try to detect shell from SHELL environment variable
    if let Ok(shell_path) = std::env::var("SHELL") {
        if shell_path.contains("zsh") {
            return Ok(Shell::Zsh);
        } else if shell_path.contains("bash") {
            return Ok(Shell::Bash);
        } else if shell_path.contains("fish") {
            return Ok(Shell::Fish);
        }
    }

    // Default to bash on Unix, PowerShell on Windows
    #[cfg(target_os = "windows")]
    return Ok(Shell::PowerShell);

    #[cfg(not(target_os = "windows"))]
    return Ok(Shell::Bash);
}

fn shell_name(shell: &Shell) -> &str {
    match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
        Shell::PowerShell => "powershell",
        Shell::Elvish => "elvish",
        _ => "unknown",
    }
}

fn get_completion_path(shell: &Shell) -> Result<(String, String), ManualError> {
    match shell {
        Shell::Bash => {
            #[cfg(target_os = "macos")]
            let dir = "/usr/local/etc/bash_completion.d".to_string();
            #[cfg(not(target_os = "macos"))]
            let dir = "/usr/share/bash-completion/completions".to_string();
            Ok((dir, "bot".to_string()))
        }
        Shell::Zsh => Ok((
            "/usr/local/share/zsh/site-functions".to_string(),
            "_bot".to_string(),
        )),
        Shell::Fish => {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
            Ok((
                format!("{}/.config/fish/completions", home),
                "bot.fish".to_string(),
            ))
        }
        Shell::PowerShell => {
            // PowerShell completions typically go in the user profile
            let profile_dir = if cfg!(windows) {
                std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".to_string())
            } else {
                std::env::var("HOME").unwrap_or_else(|_| "/root".to_string())
            };
            Ok((
                format!("{}/Documents/PowerShell", profile_dir),
                "bot.ps1".to_string(),
            ))
        }
        Shell::Elvish => {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
            Ok((
                format!("{}/.config/elvish/completions", home),
                "bot.elv".to_string(),
            ))
        }
        _ => Ok(("/tmp".to_string(), "bot_completion".to_string())),
    }
}

fn show_completion_instructions(shell: &Shell) {
    match shell {
        Shell::Zsh => {
            crate::logger::info("To enable completions, restart your shell or run:");
            println!("  source ~/.zshrc");
        }
        Shell::Bash => {
            crate::logger::info("To enable completions, restart your shell or run:");
            println!("  source /etc/bash_completion");
        }
        Shell::Fish => {
            crate::logger::info("Completions are automatically enabled for fish shell.");
        }
        Shell::PowerShell => {
            crate::logger::info("To enable completions, add to your PowerShell profile:");
            println!("  . ~/Documents/PowerShell/bot.ps1");
        }
        Shell::Elvish => {
            crate::logger::info("To enable completions, add to your rc.elv:");
            println!("  use completions/bot");
        }
        _ => {}
    }
}
