mod common;

use common::*;
use predicates::prelude::*;
use std::fs;

#[test]
fn test_list_empty_botfile() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd().arg("list").assert().success();
}

#[test]
fn test_list_shows_dependencies() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_multiple_deps());

    let output = ctx
        .bot_cmd()
        .arg("list")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let stdout = String::from_utf8_lossy(&output);
    assert!(stdout.contains("addon1") || stdout.contains("author1"));
    assert!(stdout.contains("addon2") || stdout.contains("author2"));
}

#[test]
fn test_list_shows_installation_status() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    let addons_dir = ctx.addons_path();
    fs::create_dir_all(&addons_dir).unwrap();
    let addon_dir = addons_dir.join("test-addon");
    fs::create_dir_all(&addon_dir).unwrap();
    fs::write(addon_dir.join("plugin.cfg"), "test").unwrap();

    ctx.bot_cmd().arg("list").assert().success();
}

#[test]
fn test_list_without_botfile() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("list")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Botfile").or(predicate::str::contains("not found")));
}

#[test]
fn test_list_verbose() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    ctx.bot_cmd()
        .arg("--verbose")
        .arg("list")
        .assert()
        .success();
}

#[test]
fn test_list_quiet() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    ctx.bot_cmd().arg("--quiet").arg("list").assert().success();
}
