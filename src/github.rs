use serde::Deserialize;
use std::io;

#[derive(Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub name: Option<String>,
    pub published_at: Option<String>,
    pub prerelease: bool,
}

pub fn fetch_latest_release(author: &str, name: &str) -> io::Result<Release> {
    let url = format!("https://api.github.com/repos/{}/{}/releases/latest", author, name);

    let client = reqwest::blocking::Client::new();
    let mut req = client.get(&url)
        .header("User-Agent", "godotbot")
        .header("Accept", "application/vnd.github+json");

    if let Ok(Some(token)) = crate::user::get_github_token() {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = req.send()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

    if !resp.status().is_success() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("HTTP {}", resp.status())
        ));
    }

    resp.json::<Release>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

pub fn fetch_all_releases(author: &str, name: &str) -> io::Result<Vec<Release>> {
    let url = format!("https://api.github.com/repos/{}/{}/releases", author, name);

    let client = reqwest::blocking::Client::new();
    let mut req = client.get(&url)
        .header("User-Agent", "godotbot")
        .header("Accept", "application/vnd.github+json");

    if let Ok(Some(token)) = crate::user::get_github_token() {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = req.send()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

    if !resp.status().is_success() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("HTTP {}", resp.status())
        ));
    }

    resp.json::<Vec<Release>>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

pub fn compare_versions(current: &str, latest: &str) -> bool {
    current != latest
}
