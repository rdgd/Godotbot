mod common;

use common::*;
use predicates::prelude::*;
use std::fs;

#[test]
fn test_init_creates_botfile() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("init").assert().success().stdout(
        predicate::str::contains("Botfile created")
            .or(predicate::str::contains("Creating Botfile")),
    );

    assert!(ctx.botfile_exists(), "Botfile should be created");

    let content = ctx.read_botfile();
    assert!(
        content.contains("[package]"),
        "Botfile should have [package] section"
    );
    assert!(
        content.contains("[deps]"),
        "Botfile should have [deps] section"
    );
}

#[test]
fn test_init_with_project_name() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("init")
        .arg("my-awesome-project")
        .assert()
        .success()
        .stdout(predicate::str::contains("my-awesome-project"));

    // When a project name is provided, it creates a subdirectory
    let project_dir = ctx.project_path().join("my-awesome-project");
    let botfile = project_dir.join("Botfile");
    assert!(
        botfile.exists(),
        "Botfile should be created in project subdirectory"
    );

    let content = std::fs::read_to_string(botfile).unwrap();
    assert_botfile_contains(&content, "name = \"my-awesome-project\"");
}

#[test]
fn test_init_does_not_overwrite_existing_botfile() {
    let ctx = TestContext::new();
    ctx.create_botfile("[package]\nname = \"existing\"\n\n[deps]\n");

    let _result = ctx.bot_cmd().arg("init").assert();

    // Should preserve existing content but add missing godot_version
    let content = ctx.read_botfile();
    // INI parser normalizes formatting, so check for the value (with or without spaces)
    assert!(
        content.contains("name=\"existing\"") || content.contains("name = \"existing\""),
        "Botfile should preserve the project name"
    );
    assert!(
        content.contains("godot_version"),
        "Botfile should have godot_version added if missing"
    );
}

#[test]
fn test_init_creates_project_godot_if_not_exists() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("init")
        .arg("test-project")
        .assert()
        .success();

    // Project is created in subdirectory
    let project_dir = ctx.project_path().join("test-project");
    let project_godot = project_dir.join("project.godot");
    assert!(project_godot.exists(), "project.godot should be created");

    let content = fs::read_to_string(project_godot).unwrap();
    assert!(
        content.contains("config/name"),
        "project.godot should have config/name"
    );
}

#[test]
fn test_init_does_not_overwrite_project_godot() {
    let ctx = TestContext::new();
    // Create project.godot in current directory before running init
    let project_godot = ctx.project_path().join("project.godot");
    fs::write(
        &project_godot,
        "[application]\nconfig/name=\"Existing Project\"\n",
    )
    .unwrap();

    // Init without project name uses current directory
    ctx.bot_cmd().arg("init").assert().success();

    let content = fs::read_to_string(project_godot).unwrap();
    assert!(
        content.contains("Existing Project"),
        "project.godot should not be overwritten"
    );
}

#[test]
fn test_init_extracts_bundled_addons() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("init").assert().success();

    assert!(
        ctx.addons_path().exists(),
        "addons directory should be created"
    );
}

#[test]
fn test_init_with_verbose_flag() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("--verbose")
        .arg("init")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Botfile created")
                .or(predicate::str::contains("Creating Botfile")),
        );
}

#[test]
fn test_init_with_quiet_flag() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("--quiet").arg("init").assert().success();

    assert!(ctx.botfile_exists());
}

#[test]
fn test_init_includes_godot_version_in_botfile() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("init").assert().success();

    let content = ctx.read_botfile();
    assert!(
        content.contains("godot_version"),
        "Botfile should include godot_version"
    );
    assert!(
        content.contains("godot_version = \"4.5.1\""),
        "Default Godot version should be 4.5.1"
    );
}

#[test]
fn test_init_with_custom_godot_version() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("init")
        .arg("--godot-version")
        .arg("4.2.1")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert!(
        content.contains("godot_version = \"4.2.1\""),
        "Botfile should contain specified Godot version"
    );
}

#[test]
fn test_init_sets_config_version_in_project_godot() {
    let ctx = TestContext::new();

    ctx.bot_cmd().arg("init").assert().success();

    let project_godot = ctx.project_path().join("project.godot");
    let content = fs::read_to_string(project_godot).unwrap();
    assert!(
        content.contains("config_version=5"),
        "project.godot should have config_version=5 for Godot 4.x"
    );
}

#[test]
fn test_init_with_godot_3x_version() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("init")
        .arg("--godot-version")
        .arg("3.5")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert!(
        content.contains("godot_version = \"3.5\""),
        "Botfile should contain Godot 3.5"
    );

    let project_godot = ctx.project_path().join("project.godot");
    let godot_content = fs::read_to_string(project_godot).unwrap();
    assert!(
        godot_content.contains("config_version=4"),
        "project.godot should have config_version=4 for Godot 3.x"
    );
}

#[test]
fn test_init_with_invalid_godot_version() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("init")
        .arg("--godot-version")
        .arg("invalid")
        .assert()
        .failure();
}

#[test]
fn test_init_updates_botfile_with_cli_version() {
    let ctx = TestContext::new();
    // Create Botfile with an old version
    ctx.create_botfile("[package]\nname = \"test\"\ngodot_version = \"4.2.0\"\n\n[deps]\n");

    ctx.bot_cmd()
        .arg("init")
        .arg("--godot-version")
        .arg("4.5.0")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert!(
        content.contains("godot_version=\"4.5.0\"")
            || content.contains("godot_version = \"4.5.0\""),
        "Botfile should be updated with CLI-specified version"
    );
    assert!(!content.contains("4.2.0"), "Old version should be replaced");
}

#[test]
fn test_init_adds_default_version_to_existing_botfile() {
    let ctx = TestContext::new();
    // Create Botfile without any godot_version
    ctx.create_botfile("[package]\nname = \"test\"\n\n[deps]\n");

    ctx.bot_cmd().arg("init").assert().success();

    let content = ctx.read_botfile();
    assert!(
        content.contains("godot_version"),
        "Default godot_version should be added to existing Botfile"
    );
    assert!(
        content.contains("4.5.1"),
        "Should contain the default version 4.5.1"
    );
}
