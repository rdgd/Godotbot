//! GitHub API integration for release metadata and version checking.
//!
//! Provides functions to fetch release information from GitHub's REST API.
//! Respects GITHUB_TOKEN for authentication and rate limiting.

use serde::Deserialize;
use std::io;

/// GitHub release metadata from API
#[derive(Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
}

/// Fetch the latest (non-prerelease) release for a repository.
///
/// Returns the most recent release marked as non-prerelease.
/// Uses GITHUB_TOKEN if available for authentication.
pub fn fetch_latest_release(author: &str, name: &str) -> io::Result<Release> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        author, name
    );

    let client = reqwest::blocking::Client::new();
    let mut req = client
        .get(&url)
        .header("User-Agent", "godotbot")
        .header("Accept", "application/vnd.github+json");

    if let Ok(Some(token)) = crate::user::get_github_token() {
        req = req.header("Authorization", format!("Bearer {}", token));
    }

    let resp = req.send().map_err(|e| io::Error::other(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("HTTP {}", resp.status()),
        ));
    }

    resp.json::<Release>()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

/// Simple version comparison.
///
/// Returns true if versions differ (update available).
/// Currently uses string inequality - does not parse semantic versioning.
/// Limitation: "v2.0.0" != "v2.0" even if same release.
pub fn compare_versions(current: &str, latest: &str) -> bool {
    current != latest
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===== compare_versions() =====

    #[test]
    fn test_compare_versions_identical() {
        assert!(!compare_versions("v1.0.0", "v1.0.0"));
        assert!(!compare_versions("v2.5.3", "v2.5.3"));
        assert!(!compare_versions("1.0", "1.0"));
    }

    #[test]
    fn test_compare_versions_different() {
        assert!(compare_versions("v1.0.0", "v2.0.0"));
        assert!(compare_versions("v2.0.0", "v1.0.0"));
        assert!(compare_versions("v1.0.0", "v1.0.1"));
    }

    #[test]
    fn test_compare_versions_with_prerelease() {
        assert!(compare_versions("v1.0.0", "v1.0.0-beta"));
        assert!(compare_versions("v1.0.0-alpha", "v1.0.0-beta"));
    }

    #[test]
    fn test_compare_versions_without_v_prefix() {
        assert!(!compare_versions("1.0.0", "1.0.0"));
        assert!(compare_versions("1.0.0", "2.0.0"));
    }

    #[test]
    fn test_compare_versions_mixed_formats() {
        // Current limitation: different formats are considered different
        assert!(compare_versions("v1.0", "v1.0.0"));
        assert!(compare_versions("1.0.0", "v1.0.0"));
    }

    #[test]
    fn test_compare_versions_empty() {
        assert!(!compare_versions("", ""));
        assert!(compare_versions("v1.0.0", ""));
        assert!(compare_versions("", "v1.0.0"));
    }

    #[test]
    fn test_compare_versions_special_chars() {
        assert!(!compare_versions("v1.0.0+build123", "v1.0.0+build123"));
        assert!(compare_versions("v1.0.0+build123", "v1.0.0+build456"));
    }

    // Note: We don't test fetch_latest_release() as it requires network access
    // That's better suited for integration tests
}
