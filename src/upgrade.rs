use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::github;
use crate::user;
use crate::paths;

const REPO_AUTHOR: &str = "rdgd";
const REPO_NAME: &str = "godotbot";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug)]
pub enum UpdateError {
    AlreadyUpToDate,
    NoReleasesFound,
    NoBinaryForPlatform,
    DownloadFailed(String),
    InstallFailed(String),
    GitHub(String),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyUpToDate => write!(f, "Already running the latest version"),
            Self::NoReleasesFound => write!(f, "No releases found for {}/{}", REPO_AUTHOR, REPO_NAME),
            Self::NoBinaryForPlatform => write!(f, "No binary available for your platform"),
            Self::DownloadFailed(e) => write!(f, "Failed to download update: {}", e),
            Self::InstallFailed(e) => write!(f, "Failed to install update: {}", e),
            Self::GitHub(e) => write!(f, "GitHub API error: {}", e),
        }
    }
}

impl std::error::Error for UpdateError {}

pub fn check_for_updates(silent: bool) -> Result<Option<String>, UpdateError> {
    let latest = github::fetch_latest_release(REPO_AUTHOR, REPO_NAME)
        .map_err(|e| UpdateError::GitHub(e.to_string()))?;

    if github::compare_versions(CURRENT_VERSION, &latest.tag_name) {
        if !silent {
            crate::logger::info(&format!(
                "Update available: {} -> {}",
                CURRENT_VERSION, latest.tag_name
            ));
        }
        Ok(Some(latest.tag_name))
    } else {
        if !silent {
            crate::logger::success(&format!("Already running the latest version ({})", CURRENT_VERSION));
        }
        Ok(None)
    }
}

fn prompt_user(message: &str, default_yes: bool) -> bool {
    let default_hint = if default_yes { "[Y/n]" } else { "[y/N]" };
    print!("{} {}: ", message, default_hint);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim().to_lowercase();

    if input.is_empty() {
        return default_yes;
    }

    matches!(input.as_str(), "y" | "yes")
}

fn get_platform_binary_name() -> Option<&'static str> {
    let os = env::consts::OS;
    let arch = env::consts::ARCH;

    match (os, arch) {
        ("linux", "x86_64") => Some("bot-linux-x86_64"),
        ("linux", "aarch64") => Some("bot-linux-aarch64"),
        ("macos", "x86_64") => Some("bot-macos-x86_64"),
        ("macos", "aarch64") => Some("bot-macos-aarch64"),
        ("windows", "x86_64") => Some("bot-windows-x86_64.exe"),
        _ => None,
    }
}

fn download_binary(version: &str, binary_name: &str) -> Result<Vec<u8>, UpdateError> {
    let url = format!(
        "https://github.com/{}/{}/releases/download/{}/{}",
        REPO_AUTHOR, REPO_NAME, version, binary_name
    );

    crate::logger::info(&format!("Downloading from {}", url));

    let client = reqwest::blocking::Client::new();
    let mut request = client.get(&url);

    if let Ok(Some(token)) = user::get_github_token() {
        request = request.header("Authorization", format!("Bearer {}", token));
    }

    let response = request.send()
        .map_err(|e| UpdateError::DownloadFailed(e.to_string()))?;

    if !response.status().is_success() {
        return Err(UpdateError::DownloadFailed(format!(
            "HTTP {}: {}",
            response.status(),
            url
        )));
    }

    response.bytes()
        .map(|b| b.to_vec())
        .map_err(|e| UpdateError::DownloadFailed(e.to_string()))
}

fn get_current_exe_path() -> Result<PathBuf, UpdateError> {
    env::current_exe()
        .map_err(|e| UpdateError::InstallFailed(format!("Cannot locate current executable: {}", e)))
}

fn install_binary(binary_data: Vec<u8>) -> Result<(), UpdateError> {
    let current_exe = get_current_exe_path()?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let temp_file = tempfile::NamedTempFile::new()
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot create temp file: {}", e)))?;

        fs::write(temp_file.path(), &binary_data)
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot write temp file: {}", e)))?;

        let perms = fs::Permissions::from_mode(0o755);
        fs::set_permissions(temp_file.path(), perms)
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot set permissions: {}", e)))?;

        let backup_path = current_exe.with_extension("backup");
        if backup_path.exists() {
            fs::remove_file(&backup_path).ok();
        }

        fs::rename(&current_exe, &backup_path)
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot backup current binary: {}", e)))?;

        fs::copy(temp_file.path(), &current_exe)
            .map_err(|e| {
                fs::rename(&backup_path, &current_exe).ok();
                UpdateError::InstallFailed(format!("Cannot install new binary: {}", e))
            })?;

        crate::logger::success("Update installed successfully!");
        crate::logger::info("Restart the bot for changes to take effect");

        Ok(())
    }

    #[cfg(windows)]
    {
        let temp_file = tempfile::NamedTempFile::new()
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot create temp file: {}", e)))?;

        fs::write(temp_file.path(), &binary_data)
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot write temp file: {}", e)))?;

        let backup_path = current_exe.with_extension("backup.exe");
        if backup_path.exists() {
            fs::remove_file(&backup_path).ok();
        }

        fs::rename(&current_exe, &backup_path)
            .map_err(|e| UpdateError::InstallFailed(format!("Cannot backup current binary: {}", e)))?;

        fs::copy(temp_file.path(), &current_exe)
            .map_err(|e| {
                fs::rename(&backup_path, &current_exe).ok();
                UpdateError::InstallFailed(format!("Cannot install new binary: {}", e))
            })?;

        crate::logger::success("Update installed successfully!");
        crate::logger::info("Restart the bot for changes to take effect");

        Ok(())
    }
}

pub fn perform_update(interactive: bool) -> Result<(), UpdateError> {
    crate::logger::info(&format!("Current version: {}", CURRENT_VERSION));

    let new_version = match check_for_updates(false)? {
        Some(v) => v,
        None => return Err(UpdateError::AlreadyUpToDate),
    };

    if interactive {
        if !prompt_user(&format!("Update to {}?", new_version), true) {
            crate::logger::info("Update cancelled");
            return Ok(());
        }
    }

    let binary_name = get_platform_binary_name()
        .ok_or(UpdateError::NoBinaryForPlatform)?;

    crate::logger::info(&format!("Downloading {} {}...", REPO_NAME, new_version));
    let binary_data = download_binary(&new_version, binary_name)?;

    crate::logger::info("Installing update...");
    install_binary(binary_data)?;

    Ok(())
}

fn get_last_check_timestamp() -> Option<u64> {
    let timestamp_path = get_timestamp_path().ok()?;
    let content = fs::read_to_string(&timestamp_path).ok()?;
    content.trim().parse().ok()
}

fn save_check_timestamp() -> io::Result<()> {
    let timestamp_path = get_timestamp_path()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    fs::write(&timestamp_path, now.to_string())
}

fn get_timestamp_path() -> Result<PathBuf, String> {
    let bot_dir = paths::mk_bot_dir()
        .map_err(|e| format!("Cannot locate bot directory: {}", e))?;
    Ok(PathBuf::from(bot_dir).join("last_upgrade_check"))
}

fn should_check_for_updates() -> bool {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    match get_last_check_timestamp() {
        Some(last_check) => {
            let elapsed = now - last_check;
            let one_day = 86400;
            elapsed >= one_day
        }
        None => true,
    }
}

pub fn check_for_updates_on_startup() {
    if !should_check_for_updates() {
        return;
    }

    if let Ok(Some(new_version)) = check_for_updates(true) {
        println!();
        crate::logger::info(&format!(
            "Update available: {} -> {}",
            CURRENT_VERSION, new_version
        ));
        crate::logger::info("Run 'bot upgrade' to install");
        println!();
    }

    save_check_timestamp().ok();
}
