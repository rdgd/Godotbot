mod common;

use common::*;
use predicates::prelude::*;

#[test]
fn test_cli_help() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage"));
}

#[test]
fn test_subcommand_help_init() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("init")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("init"));
}

#[test]
fn test_subcommand_help_add() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("add")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("add"));
}

#[test]
fn test_subcommand_help_install() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("install")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("install"));
}

#[test]
fn test_global_verbose_flag_before_command() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("--verbose")
        .arg("list")
        .assert()
        .success();
}

#[test]
fn test_global_quiet_flag_before_command() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd().arg("--quiet").arg("list").assert().success();
}

#[test]
fn test_short_verbose_flag() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd().arg("-v").arg("list").assert().success();
}

#[test]
fn test_short_quiet_flag() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd().arg("-q").arg("list").assert().success();
}

#[test]
fn test_no_arguments_shows_help() {
    let ctx = TestContext::new();

    let result = ctx.bot_cmd().assert().failure();

    let output = result.get_output();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Usage") || stderr.contains("required") || stderr.contains("Commands"),
        "Should show usage information when no arguments provided"
    );
}

#[test]
fn test_all_commands_exist() {
    let ctx = TestContext::new();

    let commands = vec![
        "init", "add", "remove", "install", "list", "verify", "outdated", "update", "config",
        "clean",
    ];

    for cmd in commands {
        ctx.bot_cmd().arg(cmd).arg("--help").assert().success();
    }
}
