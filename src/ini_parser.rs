use std::collections::HashMap;
use std::fmt;

/// Find the position of the key-value separator '=' that's not inside JSON objects/arrays
/// This handles cases like: my-addon = { "path": "../test" }
fn find_key_value_separator(line: &str) -> Option<usize> {
    let mut depth: i32 = 0; // Track nesting depth for braces/brackets
    let mut in_string = false;
    let mut escape_next = false;

    for (i, ch) in line.chars().enumerate() {
        if escape_next {
            escape_next = false;
            continue;
        }

        match ch {
            '\\' if in_string => escape_next = true,
            '"' if depth == 0 && !in_string => in_string = true,
            '"' if in_string => in_string = false,
            '{' | '[' if !in_string => depth += 1,
            '}' | ']' if !in_string => depth = depth.saturating_sub(1),
            '=' if depth == 0 && !in_string => return Some(i),
            _ => {}
        }
    }

    None
}

/// A generic parser for INI/CFG/TOML-like configuration files
///
/// Supports:
/// - Section headers: [section_name]
/// - Key-value pairs: key = value
/// - Quoted values: key = "value"
/// - Preserves section and entry order
#[derive(Debug, Clone)]
pub struct IniFile {
    sections: HashMap<String, Section>,
    section_order: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Section {
    entries: HashMap<String, String>,
    entry_order: Vec<String>,
}

impl IniFile {
    pub fn new() -> Self {
        IniFile {
            sections: HashMap::new(),
            section_order: Vec::new(),
        }
    }

    /// Parse INI-like content into structured data
    pub fn parse(content: &str) -> Self {
        let mut ini = IniFile::new();
        let mut current_section = String::new();

        for line in content.lines() {
            let trimmed = line.trim();

            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
                continue;
            }

            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                current_section = trimmed[1..trimmed.len() - 1].to_string();
                ini.ensure_section(&current_section);
            } else if let Some(equals_pos) = find_key_value_separator(trimmed) {
                let key = trimmed[..equals_pos].trim().to_string();
                let value = trimmed[equals_pos + 1..].trim().to_string();

                ini.set_value(&current_section, &key, &value);
            }
        }

        ini
    }

    /// Ensure a section exists, creating it if needed
    pub fn ensure_section(&mut self, section: &str) {
        if !self.sections.contains_key(section) {
            self.sections.insert(section.to_string(), Section::new());
            self.section_order.push(section.to_string());
        }
    }

    /// Get a value from a specific section and key
    pub fn get_value(&self, section: &str, key: &str) -> Option<&String> {
        self.sections.get(section).and_then(|s| s.get(key))
    }

    /// Set a value in a specific section and key
    pub fn set_value(&mut self, section: &str, key: &str, value: &str) {
        self.ensure_section(section);
        if let Some(sec) = self.sections.get_mut(section) {
            sec.insert(key.to_string(), value.to_string());
        }
    }

    /// Remove a key from a section, returns true if the key existed
    pub fn remove_key(&mut self, section: &str, key: &str) -> bool {
        if let Some(sec) = self.sections.get_mut(section) {
            sec.remove(key)
        } else {
            false
        }
    }

    /// Get a section by name
    pub fn get_section(&self, section: &str) -> Option<&Section> {
        self.sections.get(section)
    }
}

impl fmt::Display for IniFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // First output root properties (from the "" section) without a section header
        if let Some(root_section) = self.sections.get("") {
            for (key, value) in root_section.iter_ordered() {
                writeln!(f, "{}={}", key, value)?;
            }
            writeln!(f)?;
        }

        // Then output all other sections
        for section_name in &self.section_order {
            if section_name.is_empty() {
                continue; // Skip root section, already handled
            }

            writeln!(f, "[{}]", section_name)?;

            if let Some(section) = self.sections.get(section_name) {
                for (key, value) in section.iter_ordered() {
                    writeln!(f, "{}={}", key, value)?;
                }
            }

            writeln!(f)?;
        }
        Ok(())
    }
}

impl Section {
    pub fn new() -> Self {
        Section {
            entries: HashMap::new(),
            entry_order: Vec::new(),
        }
    }

    /// Get a value by key
    pub fn get(&self, key: &str) -> Option<&String> {
        self.entries.get(key)
    }

    /// Insert a key-value pair
    pub fn insert(&mut self, key: String, value: String) {
        if !self.entries.contains_key(&key) {
            self.entry_order.push(key.clone());
        }
        self.entries.insert(key, value);
    }

    /// Remove a key, returns true if it existed
    pub fn remove(&mut self, key: &str) -> bool {
        if self.entries.remove(key).is_some() {
            self.entry_order.retain(|k| k != key);
            true
        } else {
            false
        }
    }

    /// Iterate over entries in insertion order
    pub fn iter_ordered(&self) -> impl Iterator<Item = (&String, &String)> {
        self.entry_order
            .iter()
            .filter_map(move |key| self.entries.get(key).map(|value| (key, value)))
    }
}

/// Helper function to strip quotes from a value
pub fn strip_quotes(value: &str) -> &str {
    value.trim_matches('"').trim_matches('\'')
}

/// Helper function to ensure a value is quoted
#[allow(dead_code)]
pub fn ensure_quoted(value: &str) -> String {
    if (value.starts_with('"') && value.ends_with('"'))
        || (value.starts_with('\'') && value.ends_with('\''))
    {
        value.to_string()
    } else {
        format!("\"{}\"", value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic() {
        let content = r#"
[section1]
key1 = value1
key2 = "value2"

[section2]
key3 = value3
"#;
        let ini = IniFile::parse(content);

        assert_eq!(
            ini.get_value("section1", "key1"),
            Some(&"value1".to_string())
        );
        assert_eq!(
            ini.get_value("section1", "key2"),
            Some(&"\"value2\"".to_string())
        );
        assert_eq!(
            ini.get_value("section2", "key3"),
            Some(&"value3".to_string())
        );
    }

    #[test]
    fn test_set_and_get() {
        let mut ini = IniFile::new();
        ini.set_value("test", "foo", "bar");

        assert_eq!(ini.get_value("test", "foo"), Some(&"bar".to_string()));
    }

    #[test]
    fn test_remove_key() {
        let mut ini = IniFile::new();
        ini.set_value("test", "foo", "bar");

        assert!(ini.remove_key("test", "foo"));
        assert_eq!(ini.get_value("test", "foo"), None);
    }

    #[test]
    fn test_to_string() {
        let mut ini = IniFile::new();
        ini.set_value("section1", "key1", "value1");
        ini.set_value("section2", "key2", "value2");

        let output = ini.to_string();
        assert!(output.contains("[section1]"));
        assert!(output.contains("key1=value1"));
        assert!(output.contains("[section2]"));
        assert!(output.contains("key2=value2"));
    }

    #[test]
    fn test_strip_quotes() {
        assert_eq!(strip_quotes("\"hello\""), "hello");
        assert_eq!(strip_quotes("'hello'"), "hello");
        assert_eq!(strip_quotes("hello"), "hello");
    }

    #[test]
    fn test_ensure_quoted() {
        assert_eq!(ensure_quoted("hello"), "\"hello\"");
        assert_eq!(ensure_quoted("\"hello\""), "\"hello\"");
        assert_eq!(ensure_quoted("'hello'"), "'hello'");
    }
}
