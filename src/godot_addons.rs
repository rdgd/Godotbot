use include_dir::{Dir, include_dir};
use std::fs;
use std::path::Path;
use thiserror::Error;

// Embed the godot submodule directories at compile time
static REQUIRE_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/godot/require");
static GODOTBOT_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/godot/bot-editor-plugin");

#[derive(Debug, Error)]
pub enum GodotAddonsError {
    #[error("{context}: {source}")]
    IoError {
        context: String,
        #[source]
        source: std::io::Error,
    },
}

/// Extract the embedded Godot addons to the specified addons directory
pub fn extract_addons(addons_path: &str) -> Result<(), GodotAddonsError> {
    let addons = Path::new(addons_path);

    // Extract require addon (plugin files + require.gd)
    let require_addon_path = addons.join("require");
    fs::create_dir_all(&require_addon_path).map_err(|e| GodotAddonsError::IoError {
        context: format!(
            "Failed to create directory '{}'",
            require_addon_path.display()
        ),
        source: e,
    })?;

    // Extract all require addon files to addons/require/
    extract_dir_contents(&REQUIRE_DIR, &require_addon_path)?;

    // Extract godotbot addon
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

        // Skip git files
        if let Some(name) = file_path.file_name() {
            let name_str = name.to_string_lossy();
            if name_str.starts_with(".git") {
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

        // Skip .git and addons directories (flatten dependencies)
        if dir_name_str.starts_with(".git") || dir_name_str == "addons" {
            continue;
        }

        let dest = dest_path.join(dir_name);
        fs::create_dir_all(&dest).map_err(|e| GodotAddonsError::IoError {
            context: format!("Failed to create directory '{}'", dest.display()),
            source: e,
        })?;

        extract_dir_contents(subdir, &dest)?;
    }

    Ok(())
}
