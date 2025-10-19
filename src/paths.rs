use std::env;
use std::io;

#[derive(Debug)]
pub enum PathError {
    HomeNotSet,
    CurrentDirError(io::Error),
}

impl std::fmt::Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HomeNotSet => write!(
                f,
                "Home directory not found. Please set HOME (Unix/macOS) or USERPROFILE (Windows) environment variable"
            ),
            Self::CurrentDirError(e) => write!(f, "Failed to get current directory: {}", e),
        }
    }
}

/// Get the user's home directory, trying HOME first (Unix/macOS) then USERPROFILE (Windows)
fn get_home_dir() -> Result<String, PathError> {
    env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .map_err(|_| PathError::HomeNotSet)
}

impl std::error::Error for PathError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::HomeNotSet => None,
            Self::CurrentDirError(e) => Some(e),
        }
    }
}

pub fn full_botfile_path() -> Result<String, PathError> {
    let current_dir = env::current_dir().map_err(PathError::CurrentDirError)?;
    Ok(format!("{}/Botfile", current_dir.display()))
}

pub fn mk_addons_path() -> Result<String, PathError> {
    let current_dir = env::current_dir().map_err(PathError::CurrentDirError)?;
    Ok(format!("{}/addons", current_dir.display()))
}

pub fn mk_cache_path() -> Result<String, PathError> {
    let home = get_home_dir()?;
    Ok(format!("{}/.bot/cache", home))
}

pub fn mk_config_path() -> Result<String, PathError> {
    let home = get_home_dir()?;
    Ok(format!("{}/.bot/config", home))
}

pub fn mk_bot_dir() -> Result<String, PathError> {
    let home = get_home_dir()?;
    Ok(format!("{}/.bot", home))
}

pub fn get_current_dir_name() -> Result<String, PathError> {
    let current_dir = env::current_dir().map_err(PathError::CurrentDirError)?;
    let dir_name = current_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("my-project")
        .to_string();
    Ok(dir_name)
}
