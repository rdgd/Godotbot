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

    /// Extract the package into addons/ and return the directory it was installed to.
    pub fn extract(&self) -> io::Result<PathBuf> {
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
                self.clear_previous_install(&dest)?;
                Self::move_content(&content_root, &dest)?;
                self.write_install_marker(&dest)?;

                Ok(dest)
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
                self.clear_previous_install(&dest)?;
                Self::copy_dir_recursive(src, &dest)?;
                self.write_install_marker(&dest)?;

                Ok(dest)
            }
        }
    }

    /// Directory names that bot versions up to 0.0.29 installed this package under:
    /// the package name, and the package name lowercased.
    pub(crate) fn legacy_dir_names(&self) -> Vec<String> {
        let mut names = vec![self.name.clone()];
        let lower = self.name.to_lowercase();
        if lower != self.name {
            names.push(lower);
        }
        names
    }

    fn botfile_path(&self) -> Result<PathBuf, io::Error> {
        if let Some(dir) = self.find_installed_dir()? {
            return Ok(dir.join("Botfile"));
        }
        let dirname = self
            .mk_dirname()
            .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(PathBuf::from(dirname).join("Botfile"))
    }

    /// Identifier stored in an install's marker file
    fn marker_id(&self) -> String {
        format!("{}/{}", self.author, self.name)
    }

    fn write_install_marker(&self, dir: &Path) -> io::Result<()> {
        fs::write(dir.join(INSTALL_MARKER), format!("{}\n", self.marker_id()))
    }

    /// Delete `dest` before reinstalling if bot installed this package there, so files
    /// dropped by a newer version don't linger. Directories without our marker (e.g.
    /// from the Asset Library) are left alone and installed over as before.
    fn clear_previous_install(&self, dest: &Path) -> io::Result<()> {
        if read_marker(dest).as_deref() == Some(self.marker_id().as_str()) {
            fs::remove_dir_all(dest)?;
        }
        Ok(())
    }

    /// Find the addons/ directory this package is installed in. The install dir is
    /// named after the addon's own directory, which can differ from the package name.
    pub fn find_installed_dir(&self) -> io::Result<Option<PathBuf>> {
        let addons_path = paths::mk_addons_path().map_err(|e| io::Error::other(e.to_string()))?;
        find_installed_dir_in(Path::new(&addons_path), self)
    }

    /// Check if package has a plugin.cfg file and return its path relative to project root
    pub fn plugin_config_path(&self) -> io::Result<Option<String>> {
        let Some(dir) = self.find_installed_dir()? else {
            return Ok(None);
        };
        if !dir.join("plugin.cfg").exists() {
            return Ok(None);
        }
        let dir_name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(Some(format!("addons/{}/plugin.cfg", dir_name)))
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

/// File written into each install dir recording which package it belongs to.
/// Dotfiles are ignored by Godot's filesystem and exports.
const INSTALL_MARKER: &str = ".bot-package";

fn read_marker(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(INSTALL_MARKER))
        .ok()
        .map(|s| s.trim().to_string())
}

fn names_match(dir_name: &str, package_name: &str) -> bool {
    let normalize = |s: &str| s.to_lowercase().replace('-', "_");
    normalize(dir_name) == normalize(package_name)
}

fn find_installed_dir_in(addons_dir: &Path, package: &Package) -> io::Result<Option<PathBuf>> {
    if !addons_dir.is_dir() {
        return Ok(None);
    }

    let id = package.marker_id();
    let mut unmarked_match = None;

    for entry in fs::read_dir(addons_dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();

        match fs::read_to_string(path.join(INSTALL_MARKER)) {
            Ok(marker) => {
                if marker.trim() == id {
                    return Ok(Some(path));
                }
                // Belongs to another package, even if the name looks similar
            }
            Err(_) => {
                // Installed before markers existed: fall back to matching by name.
                // Prefer an exact name over a case- or separator-insensitive one.
                let dir_name = entry.file_name().to_string_lossy().into_owned();
                let exact = dir_name == package.name;
                if exact || (unmarked_match.is_none() && names_match(&dir_name, &package.name)) {
                    unmarked_match = Some(path);
                }
            }
        }
    }

    Ok(unmarked_match)
}

/// Result of [`cleanup_legacy_installs`].
#[derive(Debug, Default, PartialEq)]
pub struct LegacyCleanup {
    /// Directory names removed from addons/
    pub removed_dirs: Vec<String>,
    /// Old-style directory names left in place because they could not be confirmed
    /// to be copies of the package (they may have been installed some other way)
    pub kept_dirs: Vec<String>,
    /// `res://` plugin.cfg paths that should no longer be enabled
    pub stale_plugins: Vec<String>,
}

fn dir_names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// The `name=` value from a plugin.cfg's [plugin] section
fn plugin_cfg_name(dir: &Path) -> Option<String> {
    let content = fs::read_to_string(dir.join("plugin.cfg")).ok()?;
    let ini = crate::ini_parser::IniFile::parse(&content);
    let name = crate::ini_parser::strip_quotes(ini.get_value("plugin", "name")?).trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// Relative paths of all .gd files under `dir`
fn gd_files(dir: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.extension().is_some_and(|e| e == "gd")
                && let Ok(rel) = path.strip_prefix(root)
            {
                out.push(rel.to_path_buf());
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out
}

/// Whether `candidate` looks like another copy of the addon installed at `installed`:
/// same plugin name, or (for addons without a plugin.cfg) mostly the same scripts.
fn is_copy_of(candidate: &Path, installed: &Path) -> bool {
    if let (Some(a), Some(b)) = (plugin_cfg_name(candidate), plugin_cfg_name(installed)) {
        return a == b;
    }
    let scripts = gd_files(candidate);
    if scripts.is_empty() {
        return false;
    }
    let shared = scripts
        .iter()
        .filter(|rel| installed.join(rel).is_file())
        .count();
    shared * 5 >= scripts.len() * 4
}

fn same_dir(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (fs::metadata(a), fs::metadata(b)) {
            (Ok(ma), Ok(mb)) => ma.dev() == mb.dev() && ma.ino() == mb.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        match (fs::canonicalize(a), fs::canonicalize(b)) {
            (Ok(ca), Ok(cb)) => ca == cb,
            _ => false,
        }
    }
}

/// Remove addon directories left behind by older bot versions, which installed
/// packages under their package name (lowercased) instead of the addon's own
/// directory name. Only the exact names an older version could have produced are
/// considered. Such a directory is removed only when it is confirmed to be another
/// copy of the addon just installed; anything else (for example an addon installed
/// from the Asset Library) is kept and reported. A directory that any package in
/// `installed` now lives in is never removed, nor is the godotbot addon.
///
/// `installed` pairs each package with the directory it was just extracted to.
/// `current_plugins` are the `res://` plugin.cfg paths that are now valid.
pub fn cleanup_legacy_installs(
    addons_path: &Path,
    installed: &[(&Package, PathBuf)],
    current_plugins: &[String],
) -> io::Result<LegacyCleanup> {
    let mut protected: Vec<PathBuf> = installed.iter().map(|(_, dir)| dir.clone()).collect();
    protected.push(addons_path.join("godotbot"));

    // Exact (case-sensitive) names; res:// paths are case-sensitive in exported games
    // even where the filesystem is not.
    let protected_names: Vec<String> = protected
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    let existing = dir_names(addons_path);

    let mut result = LegacyCleanup::default();

    for (package, install_dir) in installed {
        for name in package.legacy_dir_names() {
            let plugin = format!("res://addons/{}/plugin.cfg", name);
            if protected_names.contains(&name) || current_plugins.contains(&plugin) {
                continue;
            }

            if existing.contains(&name) {
                let candidate = addons_path.join(&name);
                if !candidate.is_dir() || protected.iter().any(|p| same_dir(&candidate, p)) {
                    continue;
                }
                let ours = match read_marker(&candidate) {
                    Some(id) => id == package.marker_id(),
                    None => is_copy_of(&candidate, install_dir),
                };
                if !ours {
                    if !result.kept_dirs.contains(&name) {
                        result.kept_dirs.push(name);
                    }
                    continue;
                }
                fs::remove_dir_all(&candidate)?;
                result.removed_dirs.push(name);
            }

            if !result.stale_plugins.contains(&plugin) {
                result.stale_plugins.push(plugin);
            }
        }
    }

    Ok(result)
}

/// Remove directories bot installed (they carry its marker) that no package in
/// `keep` lives in anymore: dependencies nothing needs, or old locations of an addon
/// whose directory name changed. Directories without the marker are never touched.
/// Returns the names of the removed directories.
pub fn prune_unneeded_installs(
    addons_path: &Path,
    keep: &[(&Package, PathBuf)],
) -> io::Result<Vec<String>> {
    let mut removed = Vec::new();

    for name in dir_names(addons_path) {
        let dir = addons_path.join(&name);
        if !dir.is_dir() || name == "godotbot" {
            continue;
        }
        let Some(id) = read_marker(&dir) else {
            continue;
        };
        let needed = keep
            .iter()
            .any(|(pkg, install_dir)| pkg.marker_id() == id && same_dir(&dir, install_dir));
        if !needed {
            fs::remove_dir_all(&dir)?;
            removed.push(name);
        }
    }

    removed.sort();
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===== cleanup_legacy_installs() =====

    fn github_pkg(name: &str) -> Package {
        Package {
            author: "someone".to_string(),
            name: name.to_string(),
            version: "v1.0.0".to_string(),
            source: PackageSource::GitHub,
        }
    }

    fn make_addon(dir: &Path, plugin_name: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join("plugin.cfg"),
            format!("[plugin]\nname=\"{}\"\nscript=\"plugin.gd\"\n", plugin_name),
        )
        .unwrap();
        fs::write(dir.join("plugin.gd"), "@tool\nextends EditorPlugin\n").unwrap();
    }

    #[test]
    fn test_cleanup_removes_dir_from_old_naming() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        make_addon(&addons.join("phantom-camera"), "Phantom Camera");
        make_addon(&addons.join("phantom_camera"), "Phantom Camera");

        let pkg = github_pkg("phantom-camera");
        let installed = vec![(&pkg, addons.join("phantom_camera"))];
        let current = vec!["res://addons/phantom_camera/plugin.cfg".to_string()];

        let result = cleanup_legacy_installs(addons, &installed, &current).unwrap();

        assert_eq!(result.removed_dirs, vec!["phantom-camera"]);
        assert_eq!(
            result.stale_plugins,
            vec!["res://addons/phantom-camera/plugin.cfg"]
        );
        assert!(!addons.join("phantom-camera").exists());
        assert!(addons.join("phantom_camera").exists());
    }

    #[test]
    fn test_cleanup_keeps_dir_that_is_the_current_install() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        fs::create_dir_all(addons.join("gut")).unwrap();

        let pkg = github_pkg("Gut");
        let installed = vec![(&pkg, addons.join("gut"))];
        let current = vec!["res://addons/gut/plugin.cfg".to_string()];

        let result = cleanup_legacy_installs(addons, &installed, &current).unwrap();

        assert!(result.removed_dirs.is_empty());
        assert!(addons.join("gut").exists());
        // The mis-cased entry written by older versions is stale; the current one is not
        assert_eq!(result.stale_plugins, vec!["res://addons/Gut/plugin.cfg"]);
    }

    #[test]
    fn test_cleanup_never_removes_another_packages_install() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        // Package "foo" ships addons/bar; package "baz" ships addons/foo
        fs::create_dir_all(addons.join("bar")).unwrap();
        fs::create_dir_all(addons.join("foo")).unwrap();

        let foo = github_pkg("foo");
        let baz = github_pkg("baz");
        let installed = vec![(&foo, addons.join("bar")), (&baz, addons.join("foo"))];
        let current = vec![
            "res://addons/bar/plugin.cfg".to_string(),
            "res://addons/foo/plugin.cfg".to_string(),
        ];

        let result = cleanup_legacy_installs(addons, &installed, &current).unwrap();

        assert!(result.removed_dirs.is_empty());
        assert!(addons.join("foo").exists());
        assert!(
            !result
                .stale_plugins
                .contains(&"res://addons/foo/plugin.cfg".to_string())
        );
    }

    #[test]
    fn test_cleanup_keeps_unrelated_dir_with_old_name() {
        // e.g. something installed from the Asset Library that happens to use the name
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        make_addon(&addons.join("phantom-camera"), "Some Other Plugin");
        make_addon(&addons.join("phantom_camera"), "Phantom Camera");

        let pkg = github_pkg("phantom-camera");
        let installed = vec![(&pkg, addons.join("phantom_camera"))];
        let current = vec!["res://addons/phantom_camera/plugin.cfg".to_string()];

        let result = cleanup_legacy_installs(addons, &installed, &current).unwrap();

        assert!(result.removed_dirs.is_empty());
        assert_eq!(result.kept_dirs, vec!["phantom-camera"]);
        assert!(result.stale_plugins.is_empty());
        assert!(addons.join("phantom-camera").exists());
    }

    #[test]
    fn test_cleanup_matches_script_libraries_without_plugin_cfg() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        for dir in ["My-Lib", "my_lib"] {
            fs::create_dir_all(addons.join(dir).join("src")).unwrap();
            fs::write(addons.join(dir).join("src/core.gd"), "extends Node\n").unwrap();
            fs::write(addons.join(dir).join("index.gd"), "extends Node\n").unwrap();
        }

        let pkg = github_pkg("My-Lib");
        let installed = vec![(&pkg, addons.join("my_lib"))];

        let result = cleanup_legacy_installs(addons, &installed, &[]).unwrap();

        assert_eq!(result.removed_dirs, vec!["My-Lib"]);
        assert!(addons.join("my_lib").exists());
    }

    // ===== prune_unneeded_installs() =====

    #[test]
    fn test_prune_removes_only_unneeded_marked_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        let keep_pkg = github_pkg("kept");
        let gone_pkg = github_pkg("gone");
        for (pkg, dir) in [(&keep_pkg, "kept"), (&gone_pkg, "gone")] {
            make_addon(&addons.join(dir), dir);
            pkg.write_install_marker(&addons.join(dir)).unwrap();
        }
        make_addon(&addons.join("from_asset_library"), "Asset Library Addon");
        make_addon(&addons.join("godotbot"), "Godotbot");

        let keep = vec![(&keep_pkg, addons.join("kept"))];
        let removed = prune_unneeded_installs(addons, &keep).unwrap();

        assert_eq!(removed, vec!["gone"]);
        assert!(addons.join("kept").exists());
        assert!(addons.join("from_asset_library").exists());
        assert!(addons.join("godotbot").exists());
    }

    #[test]
    fn test_prune_removes_old_location_of_renamed_addon() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        let pkg = github_pkg("thing");
        for dir in ["thing_v1_dir", "thing_v2_dir"] {
            make_addon(&addons.join(dir), "Thing");
            pkg.write_install_marker(&addons.join(dir)).unwrap();
        }

        let keep = vec![(&pkg, addons.join("thing_v2_dir"))];
        let removed = prune_unneeded_installs(addons, &keep).unwrap();

        assert_eq!(removed, vec!["thing_v1_dir"]);
        assert!(addons.join("thing_v2_dir").exists());
    }

    // ===== clear_previous_install() =====

    #[test]
    fn test_clear_previous_install_only_clears_own_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let pkg = github_pkg("thing");

        let ours = tmp.path().join("ours");
        make_addon(&ours, "Thing");
        pkg.write_install_marker(&ours).unwrap();
        pkg.clear_previous_install(&ours).unwrap();
        assert!(!ours.exists());

        let unmarked = tmp.path().join("unmarked");
        make_addon(&unmarked, "Thing");
        pkg.clear_previous_install(&unmarked).unwrap();
        assert!(unmarked.join("plugin.cfg").exists());

        let other = tmp.path().join("other");
        make_addon(&other, "Thing");
        github_pkg("different")
            .write_install_marker(&other)
            .unwrap();
        pkg.clear_previous_install(&other).unwrap();
        assert!(other.join("plugin.cfg").exists());
    }

    // ===== find_installed_dir_in() =====

    #[test]
    fn test_find_installed_dir_by_marker() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        let pkg = github_pkg("godot-dialogue");
        fs::create_dir_all(addons.join("dialogue")).unwrap();
        pkg.write_install_marker(&addons.join("dialogue")).unwrap();

        let found = find_installed_dir_in(addons, &pkg).unwrap();
        assert_eq!(found, Some(addons.join("dialogue")));
    }

    #[test]
    fn test_find_installed_dir_unmarked_falls_back_to_name() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        fs::create_dir_all(addons.join("phantom_camera")).unwrap();
        fs::create_dir_all(addons.join("gut")).unwrap();

        assert_eq!(
            find_installed_dir_in(addons, &github_pkg("phantom-camera")).unwrap(),
            Some(addons.join("phantom_camera"))
        );
        assert_eq!(
            find_installed_dir_in(addons, &github_pkg("Gut")).unwrap(),
            Some(addons.join("gut"))
        );
    }

    #[test]
    fn test_find_installed_dir_ignores_other_packages_marker() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        fs::create_dir_all(addons.join("gut")).unwrap();
        github_pkg("other-gut-fork")
            .write_install_marker(&addons.join("gut"))
            .unwrap();

        assert_eq!(
            find_installed_dir_in(addons, &github_pkg("Gut")).unwrap(),
            None
        );
    }

    #[test]
    fn test_find_installed_dir_missing() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(
            find_installed_dir_in(&tmp.path().join("addons"), &github_pkg("x")).unwrap(),
            None
        );
    }

    #[test]
    fn test_cleanup_never_removes_godotbot() {
        let tmp = tempfile::tempdir().unwrap();
        let addons = tmp.path();
        fs::create_dir_all(addons.join("godotbot")).unwrap();
        fs::create_dir_all(addons.join("godotbot_fork")).unwrap();

        let pkg = github_pkg("godotbot");
        let installed = vec![(&pkg, addons.join("godotbot_fork"))];

        let result = cleanup_legacy_installs(addons, &installed, &[]).unwrap();

        assert!(result.removed_dirs.is_empty());
        assert!(addons.join("godotbot").exists());
        assert!(result.stale_plugins.is_empty());
    }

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
