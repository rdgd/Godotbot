use flate2::read::GzDecoder;
use crate::paths;
use crate::user;
use std::fs;
use tar::Archive;
use std::path::{Path, PathBuf};
use std::io::{Write, self, Read};
use indicatif::{ProgressBar, ProgressStyle};

#[derive(Debug, Clone)]
pub struct Package {
    pub author: String,
    pub name: String,
    pub version: String
}

impl Package {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let (author, rest) = s.trim()
            .split_once('/')
            .ok_or_else(|| format!("Invalid package format '{}': missing '/'", s))?;

        let (name, rest) = rest.trim()
            .split_once('=')
            .ok_or_else(|| format!("Invalid package format '{}': missing '='", s))?;

        let version = rest.trim();

        if !version.starts_with('"') || !version.ends_with('"') {
            return Err(format!("Invalid version format '{}': must be quoted", version));
        }

        let version_unquoted = &version[1..version.len() - 1];

        Ok(Self {
            author: author.trim().to_string(),
            name: name.trim().to_string(),
            version: version_unquoted.to_string()
        })
    }

    fn mk_url (&self) -> String {
        format!("https://github.com/{0}/{1}/archive/refs/tags/{2}.tar.gz", self.author, self.name, self.version)
    }

    fn mk_filename(&self) -> Result<String, crate::paths::PathError> {
        let cache_path = paths::mk_cache_path()?;
        Ok(format!("{}/{}-{}-{}.tar.gz", cache_path, self.author, self.name, self.version))
    }

    fn mk_dirname(&self) -> Result<String, crate::paths::PathError> {
        let addons_path = paths::mk_addons_path()?;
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

    fn send_request(&self) -> Result<reqwest::blocking::Response, io::Error> {
        let client = reqwest::blocking::Client::new();
        let mut request = client.get(self.mk_url());

        match user::get_github_token() {
            Ok(Some(token)) => {
                request = request.header("Authorization", format!("Bearer {}", token));
            }
            Ok(None) => {}, // No token configured
            Err(e) => {
                eprintln!("⚠ Warning: Failed to read GitHub token: {}", e);
            }
        }

        let response = request.send()
            .map_err(|e| {
                eprintln!("✗ Network error: {}", e);
                io::Error::new(io::ErrorKind::Other, "Failed to download")
            })?;

        response.error_for_status().map_err(|e| {
            eprintln!("✗ HTTP error: {}", e);
            eprintln!("  URL: {}", self.mk_url());
            eprintln!("  This usually means the tag doesn't exist or the repo is private");
            io::Error::new(io::ErrorKind::NotFound, "Package not found")
        })
    }

    fn stream_to_file(&self, mut response: reqwest::blocking::Response, filename: &str) -> io::Result<()> {
        let total_size = response.content_length().unwrap_or(0);
        let pb = Self::create_progress_bar(total_size);

        let mut file = fs::File::create(filename)?;
        let mut downloaded: u64 = 0;
        let mut buffer = [0; 8192];

        loop {
            let bytes_read = response.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            file.write_all(&buffer[..bytes_read])?;
            downloaded += bytes_read as u64;
            pb.set_position(downloaded);
        }

        pb.finish_with_message("✓ Downloaded to cache");
        Ok(())
    }

    pub fn download(&self) -> io::Result<()> {
        let filename = self.mk_filename()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        if Path::new(&filename).exists() {
            println!("✓ Cache hit - {}-{}-{}", self.author, self.name, self.version);
            return Ok(());
        }

        println!("⬇ Downloading {}/{} {}...", self.author, self.name, self.version);

        let response = self.send_request()?;
        self.stream_to_file(response, &filename)?;

        Ok(())
    }

    pub fn extract(&self) -> io::Result<()> {
        let filename = self.mk_filename()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        let file = fs::File::open(&filename)?;
        let tar_gz = GzDecoder::new(file);
        let mut archive = Archive::new(tar_gz);

        let dirname = self.mk_dirname()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        let dest = PathBuf::from(dirname);

        for entry_result in archive.entries()? {
            let mut entry = entry_result?;
            let entry_path = entry.path()?;

            // Strip the first component (the root directory from GitHub's archive)
            let stripped_path = entry_path.components().skip(1).collect::<PathBuf>();

            // Skip nested addons/ and .godot/ directories to avoid conflicts
            // This flattens dependencies - nested deps will be installed separately at the top level
            if let Some(first_component) = stripped_path.components().next() {
                let first_str = first_component.as_os_str().to_string_lossy();
                if first_str == "addons" || first_str == ".godot" {
                    continue; // Skip this entry
                }
            }

            let full_path = dest.join(stripped_path);
            entry.unpack(&full_path)?;
        }

        // Keep the tar.gz in cache for future use
        Ok(())
    }

    /// Get the path to the Botfile in the extracted package
    fn botfile_path(&self) -> Result<PathBuf, io::Error> {
        let dirname = self.mk_dirname()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        Ok(PathBuf::from(dirname).join("Botfile"))
    }

    /// Read and parse dependencies from this package's Botfile (if it exists)
    pub fn read_dependencies(&self) -> io::Result<Vec<Package>> {
        let botfile_path = self.botfile_path()?;

        if !botfile_path.exists() {
            // No Botfile means no dependencies
            return Ok(vec![]);
        }

        let content = fs::read_to_string(&botfile_path)?;
        Ok(Self::parse_dependencies_from_content(&content))
    }

    /// Parse dependencies from Botfile content
    fn parse_dependencies_from_content(content: &str) -> Vec<Package> {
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
                    Err(e) => eprintln!("✗ Warning: Skipping invalid dependency: {}", e),
                }
            }
        }

        packages
    }

}


