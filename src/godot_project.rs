use std::fs;
use std::path::Path;
use std::collections::HashMap;

#[derive(Debug)]
pub enum GodotProjectError {
    IoError { context: String, source: std::io::Error },
}

impl std::fmt::Display for GodotProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IoError { context, source } =>
                write!(f, "{}: {}", context, source),
        }
    }
}

impl std::error::Error for GodotProjectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError { source, .. } => Some(source),
        }
    }
}

#[derive(Debug)]
struct GodotProject {
    sections: HashMap<String, HashMap<String, String>>,
    section_order: Vec<String>,
}

impl GodotProject {
    fn new() -> Self {
        GodotProject {
            sections: HashMap::new(),
            section_order: Vec::new(),
        }
    }

    fn from_file(path: &str) -> Result<Self, GodotProjectError> {
        let content = fs::read_to_string(path).map_err(|e| GodotProjectError::IoError {
            context: format!("Failed to read project.godot at '{}'", path),
            source: e,
        })?;

        let mut project = GodotProject::new();
        let mut current_section = String::new();

        for line in content.lines() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                continue;
            }

            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                current_section = trimmed[1..trimmed.len()-1].to_string();
                if !project.sections.contains_key(&current_section) {
                    project.sections.insert(current_section.clone(), HashMap::new());
                    project.section_order.push(current_section.clone());
                }
            } else if !current_section.is_empty() && trimmed.contains('=') {
                if let Some(equals_pos) = trimmed.find('=') {
                    let key = trimmed[..equals_pos].trim().to_string();
                    let value = trimmed[equals_pos+1..].trim().to_string();

                    if let Some(section) = project.sections.get_mut(&current_section) {
                        section.insert(key, value);
                    }
                }
            }
        }

        Ok(project)
    }

    fn ensure_section(&mut self, section: &str) {
        if !self.sections.contains_key(section) {
            self.sections.insert(section.to_string(), HashMap::new());
            self.section_order.push(section.to_string());
        }
    }

    fn set_value(&mut self, section: &str, key: &str, value: &str) {
        self.ensure_section(section);
        if let Some(sec) = self.sections.get_mut(section) {
            sec.insert(key.to_string(), value.to_string());
        }
    }

    fn get_value(&self, section: &str, key: &str) -> Option<&String> {
        self.sections.get(section).and_then(|s| s.get(key))
    }

    fn to_string(&self) -> String {
        let mut result = String::new();

        for section_name in &self.section_order {
            result.push_str(&format!("[{}]\n\n", section_name));

            if let Some(section) = self.sections.get(section_name) {
                for (key, value) in section {
                    result.push_str(&format!("{}={}\n", key, value));
                }
            }

            result.push('\n');
        }

        result
    }
}

fn merge_packed_string_array(existing: &str, new_items: &[&str]) -> String {
    let mut items = Vec::new();

    if existing.starts_with("PackedStringArray(") {
        let content = existing.trim_start_matches("PackedStringArray(")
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

    let items_str = items.iter()
        .map(|s| format!("\"{}\"", s))
        .collect::<Vec<_>>()
        .join(", ");

    format!("PackedStringArray({})", items_str)
}

pub fn ensure_project_godot(project_name: &str) -> Result<(), GodotProjectError> {
    let project_path = "project.godot";
    let exists = Path::new(project_path).exists();

    let mut project = if exists {
        GodotProject::from_file(project_path)?
    } else {
        let mut p = GodotProject::new();
        p.set_value("application", "config/name", &format!("\"{}\"", project_name));
        p
    };

    let plugins = vec![
        "res://addons/godotbot/plugin.cfg",
        "res://addons/require/plugin.cfg"
    ];

    let enabled_value = if let Some(existing) = project.get_value("editor_plugins", "enabled") {
        merge_packed_string_array(existing, &plugins)
    } else {
        let items_str = plugins.iter()
            .map(|s| format!("\"{}\"", s))
            .collect::<Vec<_>>()
            .join(", ");
        format!("PackedStringArray({})", items_str)
    };

    project.set_value("editor_plugins", "enabled", &enabled_value);

    project.set_value("autoload", "require", "\"*res://addons/require/require.gd\"");

    fs::write(project_path, project.to_string()).map_err(|e| GodotProjectError::IoError {
        context: format!("Failed to write project.godot at '{}'", project_path),
        source: e,
    })?;

    Ok(())
}
