/// Maps Godot version strings to config_version values.
///
/// Godot uses config_version in project.godot to detect compatibility:
/// - Godot 3.x: config_version=4
/// - Godot 4.x: config_version=5
/// - Godot 5.x: config_version=6 (assumed)
///
/// Accepts formats like "4.5.1", "4.3", "3.5", "5.0"
pub fn parse_godot_version(version: &str) -> Result<u32, String> {
    let trimmed = version.trim();

    // Require at least major.minor format
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() < 2 {
        return Err(format!(
            "Invalid Godot version format: '{}' (expected format: 'major.minor' or 'major.minor.patch')",
            version
        ));
    }

    // Extract major version from formats like "4.5.1", "4.3", etc.
    let major = parts[0].parse::<u32>().map_err(|_| {
        format!(
            "Invalid Godot version: '{}' (major version must be a number)",
            version
        )
    })?;

    map_version_to_config(major)
}

fn map_version_to_config(major: u32) -> Result<u32, String> {
    match major {
        3 => Ok(4),
        4 => Ok(5),
        5 => Ok(6),
        _ => Err(format!(
            "Unsupported Godot major version: {} (only 3.x, 4.x, and 5.x are supported)",
            major
        )),
    }
}

/// Validates a Godot version string and returns a warning if it seems unusual.
pub fn validate_version(version: &str) -> Option<String> {
    let trimmed = version.trim();

    // Check for valid format
    if let Err(e) = parse_godot_version(trimmed) {
        return Some(e);
    }

    // Extract major.minor
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() < 2 {
        return Some(format!(
            "Version '{}' is missing minor version (expected format: 'major.minor' or 'major.minor.patch')",
            version
        ));
    }

    None
}

/// Returns the default Godot version (latest stable).
pub fn default_godot_version() -> &'static str {
    "4.5.1"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_godot_version_3x() {
        assert_eq!(parse_godot_version("3.5").unwrap(), 4);
        assert_eq!(parse_godot_version("3.5.1").unwrap(), 4);
        assert_eq!(parse_godot_version("3.0").unwrap(), 4);
    }

    #[test]
    fn test_parse_godot_version_4x() {
        assert_eq!(parse_godot_version("4.3").unwrap(), 5);
        assert_eq!(parse_godot_version("4.3.1").unwrap(), 5);
        assert_eq!(parse_godot_version("4.0").unwrap(), 5);
        assert_eq!(parse_godot_version("4.3.0").unwrap(), 5);
    }

    #[test]
    fn test_parse_godot_version_5x() {
        assert_eq!(parse_godot_version("5.0").unwrap(), 6);
        assert_eq!(parse_godot_version("5.1.0").unwrap(), 6);
    }

    #[test]
    fn test_parse_godot_version_with_whitespace() {
        assert_eq!(parse_godot_version("  4.3  ").unwrap(), 5);
        assert_eq!(parse_godot_version("\t4.3\n").unwrap(), 5);
    }

    #[test]
    fn test_parse_godot_version_invalid() {
        assert!(parse_godot_version("").is_err());
        assert!(parse_godot_version("invalid").is_err());
        assert!(parse_godot_version("4").is_err()); // Missing minor version
        assert!(parse_godot_version("99.0").is_err()); // Unsupported major version
    }

    #[test]
    fn test_validate_version() {
        assert_eq!(validate_version("4.3"), None);
        assert_eq!(validate_version("4.3.1"), None);
        assert_eq!(validate_version("3.5"), None);

        assert!(validate_version("4").is_some());
        assert!(validate_version("invalid").is_some());
        assert!(validate_version("99.0").is_some());
    }

    #[test]
    fn test_default_godot_version() {
        assert_eq!(default_godot_version(), "4.5.1");
    }
}
