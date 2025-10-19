use std::env;
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PathError {
    #[error("Home directory not found. Please set HOME (Unix/macOS) or USERPROFILE (Windows) environment variable")]
    HomeNotSet,

    #[error("Failed to get current directory: {0}")]
    CurrentDirError(#[source] io::Error),
}

/// Get the user's home directory, trying HOME first (Unix/macOS) then USERPROFILE (Windows)
fn get_home_dir() -> Result<String, PathError> {
    env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .map_err(|_| PathError::HomeNotSet)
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
