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

pub fn ensure_project_godot(project_name: &str) -> Result<(), GodotProjectError> {
    let project_path = "project.godot";
    let exists = Path::new(project_path).exists();

    let mut project = if exists {
        let content = fs::read_to_string(project_path).map_err(|e| GodotProjectError::IoError {
            context: format!("Failed to read project.godot at '{}'", project_path),
            source: e,
        })?;
        IniFile::parse(&content)
    } else {
        let mut p = IniFile::new();
        p.set_value(
            "application",
            "config/name",
            &format!("\"{}\"", project_name),
        );
        p
    };

    let plugins = vec![
        "res://addons/godotbot/plugin.cfg",
        "res://addons/require/plugin.cfg",
    ];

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
