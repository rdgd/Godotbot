mod common;

use common::*;
use predicates::prelude::*;
use std::fs;

#[test]
fn test_config_set_github_token() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("config")
        .arg("set")
        .arg("github-token")
        .arg("test-token-123")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Set")
                .or(predicate::str::contains("github-token"))
                .or(predicate::str::contains("✓")),
        );

    let config_file = ctx.config_path();
    assert!(config_file.exists(), "Config file should be created");

    let content = fs::read_to_string(config_file).unwrap();
    assert!(
        content.contains("test-token-123"),
        "Config should contain the token"
    );
}

#[test]
fn test_config_get_github_token() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("config")
        .arg("set")
        .arg("github-token")
        .arg("test-token-456")
        .assert()
        .success();

    ctx.bot_cmd()
        .arg("config")
        .arg("get")
        .arg("github-token")
        .assert()
        .success()
        .stdout(predicate::str::contains("****").or(predicate::str::contains("456")));
}

#[test]
fn test_config_get_nonexistent_key() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("config")
        .arg("get")
        .arg("nonexistent-key")
        .assert()
        .success()
        .stdout(predicate::str::contains("not set").or(predicate::str::contains("not found")));
}

#[test]
fn test_config_set_updates_existing_value() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("config")
        .arg("set")
        .arg("github-token")
        .arg("old-token")
        .assert()
        .success();

    ctx.bot_cmd()
        .arg("config")
        .arg("set")
        .arg("github-token")
        .arg("new-token")
        .assert()
        .success();

    let config_file = ctx.config_path();
    let content = fs::read_to_string(config_file).unwrap();
    assert!(
        content.contains("new-token"),
        "Config should contain new token"
    );
    assert!(
        !content.contains("old-token"),
        "Config should not contain old token"
    );
}

#[test]
fn test_config_creates_config_directory() {
    let ctx = TestContext::new();

    let config_dir = ctx.config_dir.path().join(".bot");
    assert!(
        !config_dir.exists(),
        "Config directory should not exist initially"
    );

    ctx.bot_cmd()
        .arg("config")
        .arg("set")
        .arg("github-token")
        .arg("test")
        .assert()
        .success();

    assert!(config_dir.exists(), "Config directory should be created");
}

#[test]
fn test_config_verbose() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("--verbose")
        .arg("config")
        .arg("set")
        .arg("github-token")
        .arg("test-token")
        .assert()
        .success();
}
