use include_dir::{Dir, include_dir};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

// Embed the godot plugin source directory at compile time (excludes tests)
static GODOTBOT_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/godot/src");

#[derive(Debug, Error)]
pub enum GodotAddonsError {
    #[error("{context}: {source}")]
    IoError {
        context: String,
        #[source]
        source: std::io::Error,
    },
}

/// Find an existing directory with case-insensitive name match
fn find_case_insensitive_dir(
    parent: &Path,
    name: &str,
) -> Result<Option<PathBuf>, GodotAddonsError> {
    if !parent.exists() {
        return Ok(None);
    }

    for entry in fs::read_dir(parent).map_err(|e| GodotAddonsError::IoError {
        context: format!("Failed to read directory '{}'", parent.display()),
        source: e,
    })? {
        let entry = entry.map_err(|e| GodotAddonsError::IoError {
            context: format!("Failed to read directory entry in '{}'", parent.display()),
            source: e,
        })?;

        let file_type = entry.file_type().map_err(|e| GodotAddonsError::IoError {
            context: format!("Failed to get file type for '{}'", entry.path().display()),
            source: e,
        })?;

        if file_type.is_dir() {
            let entry_name = entry.file_name();
            let entry_name_str = entry_name.to_string_lossy();
            if entry_name_str.eq_ignore_ascii_case(name) {
                return Ok(Some(entry.path()));
            }
        }
    }
    Ok(None)
}

/// Extract the embedded Godot addon to the specified addons directory
pub fn extract_addons(addons_path: &str) -> Result<(), GodotAddonsError> {
    let addons = Path::new(addons_path);

    // Extract unified godotbot addon (includes Bot.file() API + editor UI)
    let godotbot_addon_path = addons.join("godotbot");
    fs::create_dir_all(&godotbot_addon_path).map_err(|e| GodotAddonsError::IoError {
        context: format!(
            "Failed to create directory '{}'",
            godotbot_addon_path.display()
        ),
        source: e,
    })?;

    extract_dir_contents(&GODOTBOT_DIR, &godotbot_addon_path)?;

    Ok(())
}

/// Helper function to extract directory contents recursively, excluding git files and nested addons
fn extract_dir_contents(dir: &Dir, dest_path: &Path) -> Result<(), GodotAddonsError> {
    for file in dir.files() {
        let file_path = file.path();

        // Skip git files, .uid files, and project.godot
        if let Some(name) = file_path.file_name() {
            let name_str = name.to_string_lossy();
            if name_str.starts_with(".git")
                || name_str.ends_with(".uid")
                || name_str == "project.godot"
            {
                continue;
            }
        }

        let dest = dest_path.join(file_path.file_name().unwrap());
        fs::write(&dest, file.contents()).map_err(|e| GodotAddonsError::IoError {
            context: format!("Failed to write file '{}'", dest.display()),
            source: e,
        })?;
    }

    for subdir in dir.dirs() {
        let dir_name = subdir.path().file_name().unwrap();
        let dir_name_str = dir_name.to_string_lossy();

        // Skip .git, addons, and tests directories
        if dir_name_str.starts_with(".git") || dir_name_str == "addons" || dir_name_str == "tests" {
            continue;
        }

        // Check for case-insensitive directory match
        let dest = if let Some(existing_dir) = find_case_insensitive_dir(dest_path, &dir_name_str)?
        {
            existing_dir
        } else {
            // Use lowercase for new directories to ensure consistency
            let new_dest = dest_path.join(dir_name_str.to_lowercase());
            fs::create_dir_all(&new_dest).map_err(|e| GodotAddonsError::IoError {
                context: format!("Failed to create directory '{}'", new_dest.display()),
                source: e,
            })?;
            new_dest
        };

        extract_dir_contents(subdir, &dest)?;
    }

    Ok(())
}
