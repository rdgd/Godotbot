use crate::ini_parser::IniFile;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GodotProjectError {
    #[error("{context}: {source}")]
    IoError {
        context: String,
        #[source]
        source: std::io::Error,
    },
}

fn merge_packed_string_array(existing: &str, new_items: &[&str]) -> String {
    let mut items = Vec::new();

    if existing.starts_with("PackedStringArray(") {
        let content = existing
            .trim_start_matches("PackedStringArray(")
            .trim_end_matches(')');

        for item in content.split(',') {
            let trimmed = item.trim().trim_matches('"');
            if !trimmed.is_empty() {
                items.push(trimmed.to_string());
            }
        }
    }

    for &new_item in new_items {
        if !items.contains(&new_item.to_string()) {
            items.push(new_item.to_string());
        }
    }

    let items_str = items
        .iter()
        .map(|s| format!("\"{}\"", s))
        .collect::<Vec<_>>()
        .join(", ");

    format!("PackedStringArray({})", items_str)
}

pub fn ensure_project_godot(
    project_name: &str,
    godot_version: &str,
) -> Result<(), GodotProjectError> {
    let project_path = "project.godot";
    let exists = Path::new(project_path).exists();

    // Parse the Godot version to get config_version
    let config_version = crate::godot_version::parse_godot_version(godot_version).map_err(|e| {
        GodotProjectError::IoError {
            context: format!("Failed to parse Godot version '{}': {}", godot_version, e),
            source: std::io::Error::new(std::io::ErrorKind::InvalidInput, e),
        }
    })?;

    let mut project = if exists {
        let content = fs::read_to_string(project_path).map_err(|e| GodotProjectError::IoError {
            context: format!("Failed to read project.godot at '{}'", project_path),
            source: e,
        })?;
        let p = IniFile::parse(&content);

        // Check if config_version already exists and differs
        if let Some(existing_config) = p.get_value("", "config_version") {
            let existing_value: u32 = existing_config.parse().unwrap_or(0);
            if existing_value != config_version && existing_value != 0 {
                crate::logger::warning(&format!(
                    "Existing project.godot has config_version={}, but Botfile specifies Godot {} (config_version={})",
                    existing_value, godot_version, config_version
                ));
                crate::logger::info(&format!("Updating to config_version={}", config_version));
            }
        }

        p
    } else {
        let mut p = IniFile::new();
        p.set_value(
            "application",
            "config/name",
            &format!("\"{}\"", project_name),
        );
        p
    };

    // Set config_version in the root section (empty section name)
    project.set_value("", "config_version", &config_version.to_string());

    let plugins = vec!["res://addons/godotbot/plugin.cfg"];

    let enabled_value = if let Some(existing) = project.get_value("editor_plugins", "enabled") {
        merge_packed_string_array(existing, &plugins)
    } else {
        let items_str = plugins
            .iter()
            .map(|s| format!("\"{}\"", s))
            .collect::<Vec<_>>()
            .join(", ");
        format!("PackedStringArray({})", items_str)
    };

    project.set_value("editor_plugins", "enabled", &enabled_value);

    fs::write(project_path, project.to_string()).map_err(|e| GodotProjectError::IoError {
        context: format!("Failed to write project.godot at '{}'", project_path),
        source: e,
    })?;

    Ok(())
}

/// Enable a plugin in project.godot by adding it to editor_plugins/enabled
pub fn enable_plugin(plugin_path: &str) -> Result<(), GodotProjectError> {
    let project_path = "project.godot";

    if !Path::new(project_path).exists() {
        return Err(GodotProjectError::IoError {
            context: "project.godot not found".to_string(),
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Cannot enable plugin without project.godot",
            ),
        });
    }

    let content = fs::read_to_string(project_path).map_err(|e| GodotProjectError::IoError {
        context: format!("Failed to read project.godot at '{}'", project_path),
        source: e,
    })?;

    let mut project = IniFile::parse(&content);

    let plugin = format!("res://{}", plugin_path);
    let plugins = vec![plugin.as_str()];

    let enabled_value = if let Some(existing) = project.get_value("editor_plugins", "enabled") {
        merge_packed_string_array(existing, &plugins)
    } else {
        let items_str = plugins
            .iter()
            .map(|s| format!("\"{}\"", s))
            .collect::<Vec<_>>()
            .join(", ");
        format!("PackedStringArray({})", items_str)
    };

    project.set_value("editor_plugins", "enabled", &enabled_value);

    fs::write(project_path, project.to_string()).map_err(|e| GodotProjectError::IoError {
        context: format!("Failed to write project.godot at '{}'", project_path),
        source: e,
    })?;

    Ok(())
}
