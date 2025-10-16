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
    pub fn from_str (s: &str) -> Self {
        let (author, rest) = s.trim().split_once("/").unwrap();
        let (name, rest) = rest.trim().split_once("=").unwrap();
        let version = rest.trim();

        Self {
            author: author.trim().to_string(),
            name: name.trim().to_string(),
            version: version.trim()[1..version.len() - 1].to_string()
        }
    }

    fn mk_url (&self) -> String {
        format!("https://github.com/{0}/{1}/archive/refs/tags/{2}.tar.gz", self.author, self.name, self.version)
    }

    fn mk_filename (&self) -> String {
        format!("{}/{}-{}-{}.tar.gz", paths::mk_cache_path(), self.author, self.name, self.version)
    }

    fn mk_dirname (&self) -> String {
        format!("{}/{}/", paths::mk_addons_path(), self.name)
    }

    pub fn download(&self) -> io::Result<()> {
        let filename = self.mk_filename();

        // Check if already in cache
        if Path::new(&filename).exists() {
            println!("✓ Cache hit - {}-{}-{}", self.author, self.name, self.version);
            return Ok(());
        }

        println!("⬇ Downloading {}/{} {}...", self.author, self.name, self.version);

        // Build request with optional authentication
        let client = reqwest::blocking::Client::new();
        let mut request = client.get(self.mk_url());

        // Add GitHub token if available
        if let Some(token) = user::get_github_token() {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response_result = request.send();

        let response = match response_result {
            Ok(r) => r,
            Err(e) => {
                eprintln!("✗ Network error: {}", e);
                return Err(io::Error::new(io::ErrorKind::Other, "Failed to download"));
            }
        };

        let mut response = match response.error_for_status() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("✗ HTTP error: {}", e);
                eprintln!("  URL: {}", self.mk_url());
                eprintln!("  This usually means the tag doesn't exist or the repo is private");
                return Err(io::Error::new(io::ErrorKind::NotFound, "Package not found"));
            }
        };

        // Get content length for progress bar
        let total_size = response.content_length().unwrap_or(0);

        // Create progress bar
        let pb = ProgressBar::new(total_size);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("#>-")
        );

        // Download with progress
        let mut file = fs::File::create(&filename)?;
        let mut downloaded: u64 = 0;
        let mut buffer = [0; 8192]; // 8KB buffer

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

    pub fn extract(&self) -> io::Result<()> {
        let file = fs::File::open(self.mk_filename())?;
        let tar_gz = GzDecoder::new(file);
        let mut archive = Archive::new(tar_gz);

        let dest = PathBuf::from(self.mk_dirname());

        for entry_result in archive.entries()? {
            let mut entry = entry_result?;
            let entry_path = entry.path()?;

            // Strip the first component (the root directory from GitHub's archive)
            let stripped_path = entry_path.components().skip(1).collect::<PathBuf>();
            let full_path = dest.join(stripped_path);
            entry.unpack(&full_path)?;
        }

        // Keep the tar.gz in cache for future use
        Ok(())
    }
}


