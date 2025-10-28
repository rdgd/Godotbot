use crate::paths;
use crate::user;
use flate2::read::GzDecoder;
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tar::Archive;

#[derive(Debug, Clone, PartialEq)]
pub enum PackageSource {
    GitHub,
    Local { path: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Package {
    pub author: String,
    pub name: String,
    pub version: String,
    pub source: PackageSource,
}

impl Package {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let (left, rest) = s
            .trim()
            .split_once('=')
            .ok_or_else(|| format!("Invalid package format '{}': missing '='", s))?;

        let value_str = rest.trim();

        // Check if value is a JSON object (new bracket notation)
        if value_str.starts_with('{') {
            let obj: serde_json::Value = serde_json::from_str(value_str)
                .map_err(|e| format!("Invalid object syntax '{}': {}", value_str, e))?;

            if let Some(path_value) = obj.get("path") {
                let path = path_value
                    .as_str()
                    .ok_or_else(|| format!("Path value must be a string in '{}'", value_str))?;

                let name = left.trim().to_string();

                return Ok(Self {
                    author: "local".to_string(),
                    name: name.clone(),
                    version: "local".to_string(),
                    source: PackageSource::Local {
                        path: path.to_string(),
                    },
                });
            } else {
                return Err(format!(
                    "Object syntax must contain 'path' field: '{}'",
                    value_str
                ));
            }
        }

        // Handle quoted values (GitHub packages)
        if !value_str.starts_with('"') || !value_str.ends_with('"') {
            return Err(format!(
                "Invalid version format '{}': must be quoted or use object syntax {{ \"path\": \"...\" }}",
                value_str
            ));
        }
        let version = &value_str[1..value_str.len() - 1];

        // GitHub package
        let (author, name) = left
            .trim()
            .split_once('/')
            .ok_or_else(|| format!("Invalid package format '{}': missing '/'", left))?;

        let author = author.trim().to_string();
        let name = name.trim().to_string();

        Ok(Self {
            author: author.clone(),
            name: name.clone(),
            version: version.to_string(),
            source: PackageSource::GitHub,
        })
    }

    pub fn mk_url(&self) -> String {
        format!(
            "https://github.com/{0}/{1}/archive/refs/tags/{2}.tar.gz",
            self.author, self.name, self.version
        )
    }

    fn mk_filename(&self) -> Result<String, crate::paths::PathError> {
        let cache_path = paths::mk_cache_path()?;
        Ok(format!(
            "{}/{}-{}-{}.tar.gz",
            cache_path, self.author, self.name, self.version
        ))
    }

    fn mk_dirname(&self) -> Result<String, crate::paths::PathError> {
        let addons_path = paths::mk_addons_path()?;
        // Preserve original case to match plugin's internal path references
        Ok(format!("{}/{}/", addons_path, self.name))
    }

    fn create_progress_bar(total_size: u64) -> ProgressBar {
        let pb = ProgressBar::new(total_size);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("#>-")
        );
        pb
    }

    fn send_request(&self) -> Result<ureq::Response, io::Error> {
        let mut request = ureq::get(&self.mk_url());

        match user::get_github_token() {
            Ok(Some(token)) => {
                request = request.set("Authorization", &format!("Bearer {}", token));
            }
            Ok(None) => {}
            Err(e) => crate::logger::warning(&format!("Failed to read GitHub token: {}", e)),
        }

        let response = request.call().map_err(|e| {
            crate::logger::error(&format!("Network error: {}", e));
            crate::logger::error(&format!("URL: {}", self.mk_url()));
            crate::logger::error("This usually means the tag doesn't exist or the repo is private");
            io::Error::new(io::ErrorKind::NotFound, "Package not found")
        })?;

        Ok(response)
    }

    fn stream_to_file(&self, response: ureq::Response, filename: &str) -> io::Result<()> {
        let content_length = response
            .header("content-length")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let pb = Self::create_progress_bar(content_length);

        let mut file = fs::File::create(filename)?;
        let mut downloaded = 0u64;
        let mut buf = [0; 8192];
        let mut reader = response.into_reader();

        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n])?;
            downloaded += n as u64;
            pb.set_position(downloaded);
        }

        pb.finish_with_message("✓ Downloaded to cache");
        Ok(())
    }

    pub fn verify(&self) -> io::Result<bool> {
        let mut request = ureq::head(&self.mk_url());

        match user::get_github_token() {
            Ok(Some(token)) => {
                request = request.set("Authorization", &format!("Bearer {}", token));
            }
            Ok(None) => {}
            Err(_) => {}
        }

        match request.call() {
            Ok(response) => Ok(response.status() >= 200 && response.status() < 300),
            Err(_) => Ok(false),
        }
    }

    pub fn download(&self) -> io::Result<()> {
        match &self.source {
            PackageSource::GitHub => {
                let filename = self
                    .mk_filename()
                    .map_err(|e| io::Error::other(e.to_string()))?;

                if Path::new(&filename).exists() {
                    crate::logger::success(&format!(
                        "Cache hit - {}-{}-{}",
                        self.author, self.name, self.version
                    ));
                    return Ok(());
                }

                crate::logger::downloading(&format!(
                    "Downloading {}/{} {}...",
                    self.author, self.name, self.version
                ));

                let response = self.send_request()?;
                self.stream_to_file(response, &filename)?;

                Ok(())
            }
            PackageSource::Local { path, .. } => {
                crate::logger::verbose(&format!("Using local path: {}", path));
                Ok(())
            }
        }
    }

    /// Detect if a directory contains plugin content markers
    fn is_content_root(path: &Path) -> io::Result<bool> {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();

            // Check for plugin markers
            if name == "plugin.cfg" || name == "Botfile" || name.ends_with(".gd") {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Find the content root by traversing thin directory hierarchies
    fn find_content_root(start_path: &Path) -> io::Result<PathBuf> {
        let mut current = start_path.to_path_buf();

        loop {
            // Check if current directory is the content root
            if Self::is_content_root(&current)? {
                return Ok(current);
            }

            // Special case: Check for standard Godot plugin pattern (addons/plugin-name/)
            let addons_path = current.join("addons");
            if addons_path.exists() && addons_path.is_dir() {
                // List subdirectories in addons/
                let addon_entries: Vec<_> = fs::read_dir(&addons_path)?
                    .filter_map(|e| e.ok())
                    .filter(|e| {
                        if let Ok(ft) = e.file_type() {
                            ft.is_dir()
                        } else {
                            false
                        }
                    })
                    .collect();

                // If there's exactly one subdirectory in addons/, that's likely our plugin
                if addon_entries.len() == 1 {
                    return Ok(addon_entries[0].path());
                }
            }

            // List items in current directory
            let entries: Vec<_> = fs::read_dir(&current)?.filter_map(|e| e.ok()).collect();

            // Filter out .godot directories and hidden files
            let valid_entries: Vec<_> = entries
                .iter()
                .filter(|e| {
                    let name = e.file_name();
                    let name_str = name.to_string_lossy();
                    !name_str.starts_with('.') && name_str != ".godot"
                })
                .collect();

            // If we have exactly one valid directory, go deeper
            if valid_entries.len() == 1 {
                let entry = valid_entries[0];
                if entry.file_type()?.is_dir() {
                    current = entry.path();
                    continue;
                }
            }

            // Multiple items or single file = this is the content root
            return Ok(current);
        }
    }

    /// Move content from source to destination, skipping .godot directories
    /// Find an existing directory with case-insensitive name match
    fn find_case_insensitive_dir(parent: &Path, name: &str) -> io::Result<Option<PathBuf>> {
        if !parent.exists() {
            return Ok(None);
        }

        for entry in fs::read_dir(parent)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let entry_name = entry.file_name();
                let entry_name_str = entry_name.to_string_lossy();
                if entry_name_str.eq_ignore_ascii_case(name) {
                    return Ok(Some(entry.path()));
                }
            }
        }
        Ok(None)
    }

    fn move_content(src: &Path, dst: &Path) -> io::Result<()> {
        if !dst.exists() {
            fs::create_dir_all(dst)?;
        }

        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();

            // Skip .godot directories and hidden files
            if name.starts_with('.') || name == ".godot" {
                continue;
            }

            let src_path = entry.path();

            // Check for case-insensitive directory match
            let dst_path = if entry.file_type()?.is_dir() {
                if let Some(existing_dir) = Self::find_case_insensitive_dir(dst, &name)? {
                    existing_dir
                } else {
                    // Preserve original case from source
                    dst.join(&file_name)
                }
            } else {
                dst.join(&file_name)
            };

            if entry.file_type()?.is_dir() {
                Self::copy_dir_recursive(&src_path, &dst_path)?;
            } else {
                fs::copy(&src_path, &dst_path)?;
            }
        }

        Ok(())
    }

    fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
        if !dst.exists() {
            fs::create_dir_all(dst)?;
        }

        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            let src_path = entry.path();
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();

            // Check for case-insensitive directory match
            let dst_path = if ty.is_dir() {
                if let Some(existing_dir) = Self::find_case_insensitive_dir(dst, &name)? {
                    existing_dir
                } else {
                    // Preserve original case from source
                    dst.join(&file_name)
                }
            } else {
                dst.join(&file_name)
            };

            if ty.is_dir() {
                Self::copy_dir_recursive(&src_path, &dst_path)?;
            } else {
                fs::copy(&src_path, &dst_path)?;
            }
        }

        Ok(())
    }

    pub fn extract(&self) -> io::Result<()> {
        match &self.source {
            PackageSource::GitHub => {
                let filename = self
                    .mk_filename()
                    .map_err(|e| io::Error::other(e.to_string()))?;

                let dirname = self
                    .mk_dirname()
                    .map_err(|e| io::Error::other(e.to_string()))?;
                let dest = PathBuf::from(&dirname);

                // Step 1: Extract to temporary directory
                let temp_dir = tempfile::tempdir()?;
                let temp_path = temp_dir.path();

                {
                    let file = fs::File::open(&filename)?;
                    let tar_gz = GzDecoder::new(file);
                    let mut archive = Archive::new(tar_gz);
                    archive.unpack(temp_path)?;
                }

                // Step 2: Find content root by detecting plugin markers
                let content_root = Self::find_content_root(temp_path)?;

                crate::logger::verbose(&format!(
                    "Content root detected at: {}",
                    content_root.display()
                ));

                // If content_root is inside an addons/ directory, use that actual directory name
                // instead of the package name to preserve internal path references
                let dest = if let Some(parent) = content_root.parent() {
                    if parent.file_name().and_then(|n| n.to_str()) == Some("addons") {
                        // Extract actual addon directory name from content_root
                        if let Some(addon_name) = content_root.file_name() {
                            let addons_path = paths::mk_addons_path()
                                .map_err(|e| io::Error::other(e.to_string()))?;
                            PathBuf::from(addons_path).join(addon_name)
                        } else {
                            dest
                        }
                    } else {
                        dest
                    }
                } else {
                    dest
                };

                // Step 3: Move content from temp to final destination
                Self::move_content(&content_root, &dest)?;

                Ok(())
            }
            PackageSource::Local { path, .. } => {
                let src = Path::new(path);
                if !src.exists() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("Local path '{}' does not exist", path),
                    ));
                }

                let dirname = self
                    .mk_dirname()
                    .map_err(|e| io::Error::other(e.to_string()))?;
                let dest = PathBuf::from(dirname);

                crate::logger::verbose(&format!(
                    "Copying from {} to {}",
                    src.display(),
                    dest.display()
                ));
                Self::copy_dir_recursive(src, &dest)?;

                Ok(())
            }
        }
    }

    fn botfile_path(&self) -> Result<PathBuf, io::Error> {
        let dirname = self
            .mk_dirname()
            .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(PathBuf::from(dirname).join("Botfile"))
    }

    /// Check if package has a plugin.cfg file and return its path relative to project root
    pub fn plugin_config_path(&self) -> io::Result<Option<String>> {
        // Find the actual installed directory name (may differ from package name)
        let addons_path = paths::mk_addons_path().map_err(|e| io::Error::other(e.to_string()))?;
        let addons_dir = PathBuf::from(&addons_path);

        // Look for directories that might match this package (case-insensitive)
        if let Ok(entries) = fs::read_dir(&addons_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                if let Ok(file_type) = entry.file_type()
                    && file_type.is_dir()
                {
                    let dir_name = entry.file_name();
                    let dir_name_str = dir_name.to_string_lossy();

                    // Check if this directory matches our package name (case-insensitive)
                    if dir_name_str.eq_ignore_ascii_case(&self.name)
                        || dir_name_str
                            .replace('-', "_")
                            .eq_ignore_ascii_case(&self.name.replace('-', "_"))
                        || dir_name_str
                            .replace('_', "-")
                            .eq_ignore_ascii_case(&self.name.replace('_', "-"))
                    {
                        let plugin_cfg = entry.path().join("plugin.cfg");
                        if plugin_cfg.exists() {
                            // Use the actual directory name found on disk
                            let relative = format!("addons/{}/plugin.cfg", dir_name_str);
                            return Ok(Some(relative));
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    pub fn read_dependencies(&self) -> io::Result<Vec<Package>> {
        let path = self.botfile_path()?;

        if !path.exists() {
            return Ok(vec![]);
        }

        Ok(Self::parse_dependencies_from_content(&fs::read_to_string(
            &path,
        )?))
    }

    pub fn parse_dependencies_from_content(content: &str) -> Vec<Package> {
        let mut packages = vec![];
        let mut in_section = false;

        for line in content.lines() {
            let l = line.trim();
            if l == "[deps]" {
                in_section = true;
            } else if !in_section {
                continue;
            } else if l.starts_with("[") {
                break;
            } else if !l.is_empty() {
                match Package::from_str(l) {
                    Ok(pkg) => packages.push(pkg),
                    Err(e) => {
                        crate::logger::warning(&format!("Skipping invalid dependency: {}", e))
                    }
                }
            }
        }

        packages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===== Package::from_str() - GitHub format =====

    #[test]
    fn test_from_str_github_basic() {
        let pkg = Package::from_str("godotengine/godot = \"v4.0\"").unwrap();
        assert_eq!(pkg.author, "godotengine");
        assert_eq!(pkg.name, "godot");
        assert_eq!(pkg.version, "v4.0");
        assert_eq!(pkg.source, PackageSource::GitHub);
    }

    #[test]
    fn test_from_str_github_with_whitespace() {
        let pkg = Package::from_str("  author/repo  =  \"v1.2.3\"  ").unwrap();
        assert_eq!(pkg.author, "author");
        assert_eq!(pkg.name, "repo");
        assert_eq!(pkg.version, "v1.2.3");
    }

    #[test]
    fn test_from_str_github_complex_version() {
        let pkg = Package::from_str("user/project = \"v1.2.3-beta.4+build.5\"").unwrap();
        assert_eq!(pkg.version, "v1.2.3-beta.4+build.5");
    }

    #[test]
    fn test_from_str_github_hyphen_in_name() {
        let pkg = Package::from_str("cool-dev/awesome-plugin = \"v2.0.0\"").unwrap();
        assert_eq!(pkg.author, "cool-dev");
        assert_eq!(pkg.name, "awesome-plugin");
    }

    #[test]
    fn test_from_str_github_underscore_in_name() {
        let pkg = Package::from_str("my_org/my_package = \"v1.0.0\"").unwrap();
        assert_eq!(pkg.author, "my_org");
        assert_eq!(pkg.name, "my_package");
    }

    // ===== Package::from_str() - Error cases =====

    #[test]
    fn test_from_str_missing_equals() {
        let result = Package::from_str("author/repo v1.0.0");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("missing '='"));
    }

    #[test]
    fn test_from_str_missing_slash() {
        let result = Package::from_str("invalidpackage = \"v1.0.0\"");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("missing '/'"));
    }

    #[test]
    fn test_from_str_missing_quotes() {
        let result = Package::from_str("author/repo = v1.0.0");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be quoted"));
    }

    #[test]
    fn test_from_str_only_opening_quote() {
        let result = Package::from_str("author/repo = \"v1.0.0");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be quoted"));
    }

    #[test]
    fn test_from_str_only_closing_quote() {
        let result = Package::from_str("author/repo = v1.0.0\"");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be quoted"));
    }

    #[test]
    fn test_error_cases() {
        let result = Package::from_str("");
        assert!(result.is_err());

        let result = Package::from_str("=");
        assert!(result.is_err());
    }

    // ===== mk_url() =====

    #[test]
    fn test_mk_url_basic() {
        let pkg = Package {
            author: "godotengine".to_string(),
            name: "godot".to_string(),
            version: "v4.0".to_string(),
            source: PackageSource::GitHub,
        };
        assert_eq!(
            pkg.mk_url(),
            "https://github.com/godotengine/godot/archive/refs/tags/v4.0.tar.gz"
        );
    }

    #[test]
    fn test_mk_url_with_special_chars() {
        let pkg = Package {
            author: "cool-dev".to_string(),
            name: "awesome_plugin".to_string(),
            version: "v1.2.3-beta".to_string(),
            source: PackageSource::GitHub,
        };
        assert_eq!(
            pkg.mk_url(),
            "https://github.com/cool-dev/awesome_plugin/archive/refs/tags/v1.2.3-beta.tar.gz"
        );
    }

    // ===== parse_dependencies_from_content() =====

    #[test]
    fn test_parse_dependencies_empty() {
        let content = "[package]\nname = \"test\"\n\n[deps]\n";
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 0);
    }

    #[test]
    fn test_parse_dependencies_single() {
        let content = r#"[package]
name = "test"

[deps]
author/repo = "v1.0.0"
"#;
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].author, "author");
        assert_eq!(packages[0].name, "repo");
        assert_eq!(packages[0].version, "v1.0.0");
    }

    #[test]
    fn test_parse_dependencies_multiple() {
        let content = r#"[package]
name = "test"

[deps]
author1/repo1 = "v1.0.0"
author2/repo2 = "v2.0.0"
author3/repo3 = "v3.0.0"
"#;
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 3);
        assert_eq!(packages[0].name, "repo1");
        assert_eq!(packages[1].name, "repo2");
        assert_eq!(packages[2].name, "repo3");
    }

    #[test]
    fn test_parse_dependencies_with_local() {
        let content = r#"[package]
name = "test"

[deps]
author/repo = "v1.0.0"
my-addon = { "path": "../local-addon" }
"#;
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].source, PackageSource::GitHub);
        assert!(matches!(packages[1].source, PackageSource::Local { .. }));
        assert_eq!(packages[1].name, "my-addon");
    }

    #[test]
    fn test_parse_dependencies_stops_at_next_section() {
        let content = r#"[package]
name = "test"

[deps]
author/repo = "v1.0.0"

[other-section]
should-not-be-parsed = "value"
"#;
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 1);
    }

    #[test]
    fn test_parse_dependencies_no_deps_section() {
        let content = r#"[package]
name = "test"
version = "1.0.0"
"#;
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 0);
    }

    #[test]
    fn test_parse_dependencies_with_empty_lines() {
        let content = r#"[package]
name = "test"

[deps]

author1/repo1 = "v1.0.0"

author2/repo2 = "v2.0.0"

"#;
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 2);
    }

    #[test]
    fn test_parse_dependencies_skips_invalid() {
        let content = r#"[package]
name = "test"

[deps]
author/repo = "v1.0.0"
invalid-line-without-slash = "v1.0.0"
another/valid = "v2.0.0"
"#;
        // Should skip the invalid line and continue
        let packages = Package::parse_dependencies_from_content(content);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "repo");
        assert_eq!(packages[1].name, "valid");
    }

    // ===== PartialEq tests =====

    #[test]
    fn test_package_equality() {
        let pkg1 = Package::from_str("author/repo = \"v1.0.0\"").unwrap();
        let pkg2 = Package::from_str("author/repo = \"v1.0.0\"").unwrap();
        assert_eq!(pkg1, pkg2);
    }

    #[test]
    fn test_package_inequality_version() {
        let pkg1 = Package::from_str("author/repo = \"v1.0.0\"").unwrap();
        let pkg2 = Package::from_str("author/repo = \"v2.0.0\"").unwrap();
        assert_ne!(pkg1, pkg2);
    }

    #[test]
    fn test_package_source_equality() {
        let local1 = PackageSource::Local {
            path: "../addon".to_string(),
        };
        let local2 = PackageSource::Local {
            path: "../addon".to_string(),
        };
        assert_eq!(local1, local2);

        assert_eq!(PackageSource::GitHub, PackageSource::GitHub);
    }

    // ===== Package::from_str() - Bracket notation =====

    #[test]
    fn test_from_str_bracket_notation_relative() {
        let pkg = Package::from_str("my-addon = { \"path\": \"../my-addon\" }").unwrap();
        assert_eq!(pkg.author, "local");
        assert_eq!(pkg.name, "my-addon");
        assert_eq!(pkg.version, "local");
        match pkg.source {
            PackageSource::Local { path } => assert_eq!(path, "../my-addon"),
            _ => panic!("Expected Local source"),
        }
    }

    #[test]
    fn test_from_str_bracket_notation_absolute() {
        let pkg =
            Package::from_str("test-lib = { \"path\": \"/home/user/libs/test-lib\" }").unwrap();
        assert_eq!(pkg.name, "test-lib");
        match pkg.source {
            PackageSource::Local { path } => assert_eq!(path, "/home/user/libs/test-lib"),
            _ => panic!("Expected Local source"),
        }
    }

    #[test]
    fn test_from_str_bracket_notation_with_whitespace() {
        let pkg = Package::from_str("  addon  =  {  \"path\":  \"../addon\"  }  ").unwrap();
        assert_eq!(pkg.name, "addon");
        match pkg.source {
            PackageSource::Local { path } => assert_eq!(path, "../addon"),
            _ => panic!("Expected Local source"),
        }
    }

    #[test]
    fn test_from_str_bracket_notation_missing_path_field() {
        let result = Package::from_str("addon = { \"other\": \"value\" }");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must contain 'path' field"));
    }

    #[test]
    fn test_from_str_bracket_notation_invalid_json() {
        let result = Package::from_str("addon = { path: ../addon }");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid object syntax"));
    }

    #[test]
    fn test_from_str_bracket_notation_path_not_string() {
        let result = Package::from_str("addon = { \"path\": 123 }");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be a string"));
    }
}
