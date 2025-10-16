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

    // May succeed or fail depending on implementation, but should not overwrite
    let content = ctx.read_botfile();
    assert_botfile_contains(&content, "name = \"existing\"");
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
