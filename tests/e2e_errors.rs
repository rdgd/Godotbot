mod common;

use common::*;
use predicates::prelude::*;

#[test]
fn test_invalid_command() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("invalid-command").assert().failure();
}

#[test]
fn test_missing_required_arguments() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("add")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required").or(predicate::str::contains("Usage")));
}

#[test]
fn test_malformed_botfile() {
    let ctx = TestContext::new();
    ctx.create_botfile("this is not valid INI format {{{}}}");

    // The parser is lenient and will parse what it can
    ctx.bot_cmd().arg("list").assert().success().stdout(
        predicate::str::contains("No dependencies").or(predicate::str::contains("dependencies")),
    );
}

#[test]
fn test_add_with_missing_slash() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("add")
        .arg("invalid-package-name-no-slash")
        .arg("v1.0.0")
        .assert()
        .failure();
}

#[test]
fn test_install_with_nonexistent_local_path() {
    let ctx = TestContext::new();
    ctx.create_botfile(
        r#"[package]
name = "test"
version = "0.1.0"

[deps]
path:/nonexistent/path = "local"
"#,
    );

    // Install completes but logs an error to stderr
    ctx.bot_cmd()
        .arg("install")
        .assert()
        .success()
        .stderr(predicate::str::contains("does not exist").or(predicate::str::contains("Failed")));
}

#[test]
fn test_config_get_without_key() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("config")
        .arg("get")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required").or(predicate::str::contains("Usage")));
}

#[test]
fn test_config_set_without_value() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("config")
        .arg("set")
        .arg("github-token")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required").or(predicate::str::contains("Usage")));
}

#[test]
fn test_remove_without_package() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("remove")
        .assert()
        .failure()
        .stderr(predicate::str::contains("required").or(predicate::str::contains("Usage")));
}

#[test]
fn test_help_command() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage").or(predicate::str::contains("Commands")));
}

#[test]
fn test_version_command() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("bot").or(predicate::str::contains("0.")));
}

#[test]
fn test_invalid_flag() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("--invalid-flag").assert().failure();
}

#[test]
fn test_conflicting_flags() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    // CLI allows conflicting flags (one takes precedence)
    ctx.bot_cmd()
        .arg("--verbose")
        .arg("--quiet")
        .arg("list")
        .assert()
        .success();
}
