use include_dir::{include_dir, Dir};
use std::fs;
use std::path::Path;

// Embed the godot submodule directories at compile time
static REQUIRE_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/godot/require");
static GODOTBOT_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/godot/bot-editor-plugin");

#[derive(Debug)]
pub enum GodotAddonsError {
    IoError { context: String, source: std::io::Error },
}

impl std::fmt::Display for GodotAddonsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IoError { context, source } =>
                write!(f, "{}: {}", context, source),
        }
    }
}

impl std::error::Error for GodotAddonsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError { source, .. } => Some(source),
        }
    }
}

/// Extract the embedded Godot addons to the specified addons directory
pub fn extract_addons(addons_path: &str) -> Result<(), GodotAddonsError> {
    let addons = Path::new(addons_path);

    // Extract require addon (plugin files + require.gd)
    let require_addon_path = addons.join("require");
    fs::create_dir_all(&require_addon_path).map_err(|e| GodotAddonsError::IoError {
        context: format!("Failed to create directory '{}'", require_addon_path.display()),
        source: e,
    })?;

    // Extract plugin directory contents to addons/require/
    if let Some(plugin_dir) = REQUIRE_DIR.get_dir("plugin") {
        extract_dir_contents(plugin_dir, &require_addon_path)?;
    }

    // Extract require.gd to addons/require/
    if let Some(require_file) = REQUIRE_DIR.get_file("require.gd") {
        let dest = require_addon_path.join("require.gd");
        fs::write(&dest, require_file.contents()).map_err(|e| GodotAddonsError::IoError {
            context: format!("Failed to write file '{}'", dest.display()),
            source: e,
        })?;
    }

    // Extract require_registry.gd to addons/require/
    if let Some(registry_file) = REQUIRE_DIR.get_file("require_registry.gd") {
        let dest = require_addon_path.join("require_registry.gd");
        fs::write(&dest, registry_file.contents()).map_err(|e| GodotAddonsError::IoError {
            context: format!("Failed to write file '{}'", dest.display()),
            source: e,
        })?;
    }

    // Extract godotbot addon
    let godotbot_addon_path = addons.join("godotbot");
    fs::create_dir_all(&godotbot_addon_path).map_err(|e| GodotAddonsError::IoError {
        context: format!("Failed to create directory '{}'", godotbot_addon_path.display()),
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
