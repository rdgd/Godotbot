mod common;

use common::*;
use predicates::prelude::*;
use std::fs;

#[test]
fn test_clean_removes_cache() {
    let ctx = TestContext::new();

    let cache_dir = ctx.cache_path();
    fs::create_dir_all(&cache_dir).unwrap();

    let test_file = cache_dir.join("test-author-test-package-v1.0.0.tar.gz");
    fs::write(&test_file, "fake package data").unwrap();

    assert!(
        test_file.exists(),
        "Test cache file should exist before clean"
    );

    ctx.bot_cmd().arg("clean").assert().success().stdout(
        predicate::str::contains("Cleared")
            .or(predicate::str::contains("cache"))
            .or(predicate::str::contains("✓")),
    );

    assert!(
        !test_file.exists() || !cache_dir.exists(),
        "Cache should be cleared"
    );
}

#[test]
fn test_clean_with_empty_cache() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("clean").assert().success();
}

#[test]
fn test_clean_verbose() {
    let ctx = TestContext::new();

    let cache_dir = ctx.cache_path();
    fs::create_dir_all(&cache_dir).unwrap();
    fs::write(cache_dir.join("test.tar.gz"), "data").unwrap();

    ctx.bot_cmd()
        .arg("--verbose")
        .arg("clean")
        .assert()
        .success();
}

#[test]
fn test_clean_quiet() {
    let ctx = TestContext::new();

    let cache_dir = ctx.cache_path();
    fs::create_dir_all(&cache_dir).unwrap();
    fs::write(cache_dir.join("test.tar.gz"), "data").unwrap();

    ctx.bot_cmd().arg("--quiet").arg("clean").assert().success();
}
