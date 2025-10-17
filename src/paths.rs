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
            Self::HomeNotSet => write!(f, "HOME environment variable not set"),
            Self::CurrentDirError(e) => write!(f, "Failed to get current directory: {}", e),
        }
    }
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
    let home = env::var("HOME").map_err(|_| PathError::HomeNotSet)?;
    Ok(format!("{}/.bot/cache", home))
}

pub fn mk_config_path() -> Result<String, PathError> {
    let home = env::var("HOME").map_err(|_| PathError::HomeNotSet)?;
    Ok(format!("{}/.bot/config", home))
}
