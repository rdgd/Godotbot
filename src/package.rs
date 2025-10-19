use flate2::read::GzDecoder;
use crate::paths;
use crate::user;
use std::fs;
use tar::Archive;
use std::path::{Path, PathBuf};
use std::io::{Write, self, Read};
use indicatif::{ProgressBar, ProgressStyle};

#[derive(Debug, Clone)]
pub enum PackageSource {
    GitHub {
        author: String,
        name: String,
        version: String
    },
    Local {
        path: String,
        name: String
    },
}

#[derive(Debug, Clone)]
pub struct Package {
    pub author: String,
    pub name: String,
    pub version: String,
    pub source: PackageSource,
}

impl Package {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let (left, rest) = s.trim()
            .split_once('=')
            .ok_or_else(|| format!("Invalid package format '{}': missing '='", s))?;

        let ver_part = rest.trim();
        if !ver_part.starts_with('"') || !ver_part.ends_with('"') {
            return Err(format!("Invalid version format '{}': must be quoted", ver_part));
        }
        let version = &ver_part[1..ver_part.len() - 1];

        if left.trim().starts_with("path:") {
            let path = left.trim().strip_prefix("path:").unwrap().trim();
            let name = Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| format!("Invalid path '{}': cannot determine name", path))?
                .to_string();

            Ok(Self {
                author: "local".to_string(),
                name: name.clone(),
                version: "local".to_string(),
                source: PackageSource::Local {
                    path: path.to_string(),
                    name,
                },
            })
        } else {
            let (author, name) = left.trim()
                .split_once('/')
                .ok_or_else(|| format!("Invalid package format '{}': missing '/'", left))?;

            let author = author.trim().to_string();
            let name = name.trim().to_string();

            Ok(Self {
                author: author.clone(),
                name: name.clone(),
                version: version.to_string(),
                source: PackageSource::GitHub {
                    author,
                    name,
                    version: version.to_string(),
                },
            })
        }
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
            Ok(None) => {},
            Err(e) => eprintln!("Warning: Failed to read GitHub token: {}", e),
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
        let pb = Self::create_progress_bar(response.content_length().unwrap_or(0));

        let mut file = fs::File::create(filename)?;
        let mut downloaded = 0u64;
        let mut buf = [0; 8192];

        loop {
            let n = response.read(&mut buf)?;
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
        let client = reqwest::blocking::Client::new();
        let mut request = client.head(self.mk_url());

        match user::get_github_token() {
            Ok(Some(token)) => {
                request = request.header("Authorization", format!("Bearer {}", token));
            }
            Ok(None) => {},
            Err(_) => {},
        }

        match request.send() {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    pub fn download(&self) -> io::Result<()> {
        match &self.source {
            PackageSource::GitHub { .. } => {
                let filename = self.mk_filename()
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

                if Path::new(&filename).exists() {
                    crate::logger::success(&format!("Cache hit - {}-{}-{}", self.author, self.name, self.version));
                    return Ok(());
                }

                crate::logger::downloading(&format!("Downloading {}/{} {}...", self.author, self.name, self.version));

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

    fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
        if !dst.exists() {
            fs::create_dir_all(dst)?;
        }

        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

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
            PackageSource::GitHub { .. } => {
                let filename = self.mk_filename()
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
                let file = fs::File::open(&filename)?;
                let tar_gz = GzDecoder::new(file);
                let mut archive = Archive::new(tar_gz);

                let dirname = self.mk_dirname()
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
                let dest = PathBuf::from(dirname);

                // Directory flattening during extraction
                for entry_result in archive.entries()? {
                    let mut entry = entry_result?;
                    let path = entry.path()?;

                    // GitHub archives wrap in top-level dir (repo-tag/)
                    // Skip it to extract directly into addons/package-name/
                    let stripped = path.components().skip(1).collect::<PathBuf>();

                    // Skip nested addons/ and .godot/ directories
                    // Prevents: addons/foo/addons/bar -> addons/foo/bar
                    // Avoids: .godot/ metadata files
                    if let Some(first) = stripped.components().next() {
                        let s = first.as_os_str().to_string_lossy();
                        if s == "addons" || s == ".godot" {
                            continue;
                        }
                    }

                    entry.unpack(&dest.join(stripped))?;
                }

                Ok(())
            }
            PackageSource::Local { path, .. } => {
                let src = Path::new(path);
                if !src.exists() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("Local path '{}' does not exist", path)
                    ));
                }

                let dirname = self.mk_dirname()
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
                let dest = PathBuf::from(dirname);

                crate::logger::verbose(&format!("Copying from {} to {}", src.display(), dest.display()));
                Self::copy_dir_recursive(src, &dest)?;

                Ok(())
            }
        }
    }

    fn botfile_path(&self) -> Result<PathBuf, io::Error> {
        let dirname = self.mk_dirname()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
        Ok(PathBuf::from(dirname).join("Botfile"))
    }

    pub fn read_dependencies(&self) -> io::Result<Vec<Package>> {
        let path = self.botfile_path()?;

        if !path.exists() {
            return Ok(vec![]);
        }

        Ok(Self::parse_dependencies_from_content(&fs::read_to_string(&path)?))
    }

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


