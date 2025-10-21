use std::env;
use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PathError {
    #[error(
        "Home directory not found. Please set HOME (Unix/macOS) or USERPROFILE (Windows) environment variable"
    )]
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

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::env;

    // ===== get_home_dir() =====

    #[test]
    #[serial]
    fn test_get_home_dir_with_home_set() {
        unsafe {
            env::set_var("HOME", "/home/testuser");
        }
        let result = get_home_dir();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/home/testuser");
        unsafe {
            env::remove_var("HOME");
        }
    }

    #[test]
    #[serial]
    fn test_get_home_dir_with_userprofile_set() {
        unsafe {
            env::remove_var("HOME");
            env::set_var("USERPROFILE", "C:\\Users\\testuser");
        }
        let result = get_home_dir();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "C:\\Users\\testuser");
        unsafe {
            env::remove_var("USERPROFILE");
        }
    }

    #[test]
    #[serial]
    fn test_get_home_dir_prefers_home() {
        unsafe {
            env::set_var("HOME", "/home/testuser");
            env::set_var("USERPROFILE", "C:\\Users\\other");
        }
        let result = get_home_dir();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/home/testuser");
        unsafe {
            env::remove_var("HOME");
            env::remove_var("USERPROFILE");
        }
    }

    // ===== mk_cache_path() =====

    #[test]
    #[serial]
    fn test_mk_cache_path_unix() {
        unsafe {
            env::set_var("HOME", "/home/testuser");
        }
        let result = mk_cache_path();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/home/testuser/.bot/cache");
        unsafe {
            env::remove_var("HOME");
        }
    }

    #[test]
    #[serial]
    fn test_mk_cache_path_windows() {
        unsafe {
            env::remove_var("HOME");
            env::set_var("USERPROFILE", "C:\\Users\\testuser");
        }
        let result = mk_cache_path();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "C:\\Users\\testuser/.bot/cache");
        unsafe {
            env::remove_var("USERPROFILE");
        }
    }

    // ===== mk_config_path() =====

    #[test]
    #[serial]
    fn test_mk_config_path_unix() {
        unsafe {
            env::set_var("HOME", "/home/testuser");
        }
        let result = mk_config_path();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/home/testuser/.bot/config");
        unsafe {
            env::remove_var("HOME");
        }
    }

    #[test]
    #[serial]
    fn test_mk_config_path_windows() {
        unsafe {
            env::remove_var("HOME");
            env::set_var("USERPROFILE", "C:\\Users\\testuser");
        }
        let result = mk_config_path();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "C:\\Users\\testuser/.bot/config");
        unsafe {
            env::remove_var("USERPROFILE");
        }
    }

    // ===== mk_bot_dir() =====

    #[test]
    #[serial]
    fn test_mk_bot_dir_unix() {
        unsafe {
            env::set_var("HOME", "/home/testuser");
        }
        let result = mk_bot_dir();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/home/testuser/.bot");
        unsafe {
            env::remove_var("HOME");
        }
    }

    #[test]
    #[serial]
    fn test_mk_bot_dir_windows() {
        unsafe {
            env::remove_var("HOME");
            env::set_var("USERPROFILE", "C:\\Users\\testuser");
        }
        let result = mk_bot_dir();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "C:\\Users\\testuser/.bot");
        unsafe {
            env::remove_var("USERPROFILE");
        }
    }

    // ===== full_botfile_path() and mk_addons_path() =====
    // These use current_dir() which we can't easily mock, so we just test they work

    #[test]
    fn test_full_botfile_path_returns_ok() {
        let result = full_botfile_path();
        assert!(result.is_ok());
        assert!(result.unwrap().ends_with("/Botfile"));
    }

    #[test]
    fn test_mk_addons_path_returns_ok() {
        let result = mk_addons_path();
        assert!(result.is_ok());
        assert!(result.unwrap().ends_with("/addons"));
    }

    #[test]
    fn test_get_current_dir_name_returns_ok() {
        let result = get_current_dir_name();
        assert!(result.is_ok());
        // Should return a non-empty string
        assert!(!result.unwrap().is_empty());
    }
}
