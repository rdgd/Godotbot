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

/// A line-preserving project.godot editor that handles multi-line values
struct ProjectGodotEditor {
    lines: Vec<String>,
}

impl ProjectGodotEditor {
    fn parse(content: &str) -> Self {
        Self {
            lines: content.lines().map(|s| s.to_string()).collect(),
        }
    }

    /// Find the line index where a section starts
    /// Returns None for empty section names (root section)
    fn find_section(&self, section: &str) -> Option<usize> {
        // Root section (empty string) has no header, return None
        if section.is_empty() {
            return None;
        }
        let target = format!("[{}]", section);
        self.lines.iter().position(|line| line.trim() == target)
    }

    /// Find a key within a section, returns the line index
    fn find_key_in_section(&self, section_idx: usize, key: &str) -> Option<usize> {
        let key_prefix = format!("{}=", key);

        for i in (section_idx + 1)..self.lines.len() {
            let line = self.lines[i].trim();

            // Stop if we hit another section
            if line.starts_with('[') && line.ends_with(']') {
                break;
            }

            // Check if this line starts with our key
            if line.starts_with(&key_prefix) {
                return Some(i);
            }
        }
        None
    }

    /// Get the value of a key (single-line only)
    fn get_value(&self, section: &str, key: &str) -> Option<String> {
        let section_idx = self.find_section(section)?;
        let key_idx = self.find_key_in_section(section_idx, key)?;

        let line = &self.lines[key_idx];
        let parts: Vec<&str> = line.splitn(2, '=').collect();
        if parts.len() == 2 {
            Some(parts[1].trim().to_string())
        } else {
            None
        }
    }

    /// Set a single-line value, creating section if needed
    fn set_value(&mut self, section: &str, key: &str, value: &str) {
        // Special handling for root section (empty string section name)
        if section.is_empty() {
            let key_prefix = format!("{}=", key);

            // Find where root section ends (before first real section header)
            let root_end = self
                .lines
                .iter()
                .position(|line| {
                    let trimmed = line.trim();
                    trimmed.starts_with('[') && trimmed.ends_with(']')
                })
                .unwrap_or(self.lines.len());

            // Look for existing key in root section
            for i in 0..root_end {
                let line = self.lines[i].trim();
                if line.starts_with(&key_prefix) {
                    // Update existing key
                    self.lines[i] = format!("{}={}", key, value);
                    return;
                }
            }

            // Key doesn't exist, insert before first section
            self.lines.insert(root_end, format!("{}={}", key, value));
            return;
        }

        // Handle normal sections
        let section_idx = match self.find_section(section) {
            Some(idx) => idx,
            None => {
                // Add section at the end
                if !self.lines.is_empty() && !self.lines.last().unwrap().is_empty() {
                    self.lines.push(String::new());
                }
                self.lines.push(format!("[{}]", section));
                self.lines.len() - 1
            }
        };

        // Try to find existing key
        if let Some(key_idx) = self.find_key_in_section(section_idx, key) {
            // Update existing line
            self.lines[key_idx] = format!("{}={}", key, value);
        } else {
            // Insert new key after section header
            self.lines
                .insert(section_idx + 1, format!("{}={}", key, value));
        }
    }
}

impl std::fmt::Display for ProjectGodotEditor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut in_empty_section = false;
        let mut output_lines = Vec::new();

        for line in &self.lines {
            let trimmed = line.trim();

            // Detect and skip malformed empty section headers
            if trimmed == "[]" {
                in_empty_section = true;
                continue;
            }

            // If we were in an empty section and hit a new section, stop skipping
            if in_empty_section {
                if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed != "[]" {
                    in_empty_section = false;
                } else if !trimmed.is_empty() && !trimmed.starts_with(';') {
                    // Skip content in empty section (unless it's a comment)
                    continue;
                }
            }

            output_lines.push(line.clone());
        }

        write!(f, "{}", output_lines.join("\n") + "\n")
    }
}

fn parse_packed_string_array(value: &str) -> Vec<String> {
    let mut items = Vec::new();

    if value.starts_with("PackedStringArray(") {
        let content = value
            .trim_start_matches("PackedStringArray(")
            .trim_end_matches(')');

        for item in content.split(',') {
            let trimmed = item.trim().trim_matches('"');
            if !trimmed.is_empty() {
                items.push(trimmed.to_string());
            }
        }
    }

    items
}

fn format_packed_string_array(items: &[String]) -> String {
    let items_str = items
        .iter()
        .map(|s| format!("\"{}\"", s))
        .collect::<Vec<_>>()
        .join(", ");

    format!("PackedStringArray({})", items_str)
}

fn merge_packed_string_array(existing: &str, new_items: &[&str]) -> String {
    let mut items = parse_packed_string_array(existing);

    for &new_item in new_items {
        if !items.contains(&new_item.to_string()) {
            items.push(new_item.to_string());
        }
    }

    format_packed_string_array(&items)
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
        let editor = ProjectGodotEditor::parse(&content);

        // Check if config_version already exists and differs
        if let Some(existing_config) = editor.get_value("", "config_version") {
            let existing_value: u32 = existing_config.parse().unwrap_or(0);
            if existing_value != config_version && existing_value != 0 {
                crate::logger::warning(&format!(
                    "Existing project.godot has config_version={}, but Botfile specifies Godot {} (config_version={})",
                    existing_value, godot_version, config_version
                ));
                crate::logger::info(&format!("Updating to config_version={}", config_version));
            }
        }

        editor
    } else {
        // Create minimal project.godot
        let content = format!(
            "config_version={}\n\n[application]\nconfig/name=\"{}\"\n",
            config_version, project_name
        );
        ProjectGodotEditor::parse(&content)
    };

    // Set config_version in the root section (empty section name)
    project.set_value("", "config_version", &config_version.to_string());

    let plugins = vec!["res://addons/godotbot/plugin.cfg"];

    let enabled_value = if let Some(existing) = project.get_value("editor_plugins", "enabled") {
        merge_packed_string_array(&existing, &plugins)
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

    let mut project = ProjectGodotEditor::parse(&content);

    let plugin = format!("res://{}", plugin_path);
    let plugins = vec![plugin.as_str()];

    let enabled_value = if let Some(existing) = project.get_value("editor_plugins", "enabled") {
        merge_packed_string_array(&existing, &plugins)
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

/// Return `existing` without the items in `to_remove`, plus the items that were removed.
fn remove_from_packed_string_array(existing: &str, to_remove: &[String]) -> (String, Vec<String>) {
    let (removed, kept): (Vec<String>, Vec<String>) = parse_packed_string_array(existing)
        .into_iter()
        .partition(|item| to_remove.contains(item));
    (format_packed_string_array(&kept), removed)
}

/// Remove `res://` plugin paths from editor_plugins/enabled in project.godot.
/// Returns the paths that were actually removed. A missing project.godot is not an error.
pub fn disable_plugins(plugin_paths: &[String]) -> Result<Vec<String>, GodotProjectError> {
    let project_path = "project.godot";

    if plugin_paths.is_empty() || !Path::new(project_path).exists() {
        return Ok(vec![]);
    }

    let content = fs::read_to_string(project_path).map_err(|e| GodotProjectError::IoError {
        context: format!("Failed to read project.godot at '{}'", project_path),
        source: e,
    })?;

    let mut project = ProjectGodotEditor::parse(&content);

    let Some(existing) = project.get_value("editor_plugins", "enabled") else {
        return Ok(vec![]);
    };

    let (new_value, removed) = remove_from_packed_string_array(&existing, plugin_paths);
    if removed.is_empty() {
        return Ok(vec![]);
    }

    project.set_value("editor_plugins", "enabled", &new_value);

    fs::write(project_path, project.to_string()).map_err(|e| GodotProjectError::IoError {
        context: format!("Failed to write project.godot at '{}'", project_path),
        source: e,
    })?;

    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_from_packed_string_array() {
        let existing = r#"PackedStringArray("res://addons/godotbot/plugin.cfg", "res://addons/Gut/plugin.cfg", "res://addons/gut/plugin.cfg")"#;
        let (value, removed) =
            remove_from_packed_string_array(existing, &["res://addons/Gut/plugin.cfg".to_string()]);

        assert_eq!(
            value,
            r#"PackedStringArray("res://addons/godotbot/plugin.cfg", "res://addons/gut/plugin.cfg")"#
        );
        assert_eq!(removed, vec!["res://addons/Gut/plugin.cfg"]);
    }

    #[test]
    fn test_remove_from_packed_string_array_nothing_matches() {
        let existing = r#"PackedStringArray("res://addons/godotbot/plugin.cfg")"#;
        let (value, removed) =
            remove_from_packed_string_array(existing, &["res://addons/x/plugin.cfg".to_string()]);

        assert_eq!(value, existing);
        assert!(removed.is_empty());
    }
}
