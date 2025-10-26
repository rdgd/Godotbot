mod common;

use common::*;
use predicates::prelude::*;
use std::fs;

#[test]
fn test_install_with_empty_deps() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd().arg("install").assert().success();
}

#[test]
fn test_install_without_botfile() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("install")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Botfile").or(predicate::str::contains("not found")));
}

#[test]
fn test_install_creates_addons_directory() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd().arg("install").assert().success();

    assert!(
        ctx.addons_path().exists(),
        "addons directory should be created"
    );
}

#[test]
fn test_install_with_local_path_dependency() {
    let ctx = TestContext::new();

    let local_addon = ctx.create_mock_addon("local-addon", false);

    let botfile = format!(
        r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
local-addon = {{ "path": "{}" }}
"#,
        ctx.path_for_json(&local_addon)
    );
    ctx.create_botfile(&botfile);

    ctx.bot_cmd().arg("install").assert().success();

    assert!(
        ctx.addon_exists("local-addon"),
        "Local addon should be copied to addons/"
    );
}

#[test]
fn test_install_with_multiple_local_dependencies() {
    let ctx = TestContext::new();

    let addon1 = ctx.create_mock_addon("addon1", false);
    let addon2 = ctx.create_mock_addon("addon2", false);

    let botfile = format!(
        r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
addon1 = {{ "path": "{}" }}
addon2 = {{ "path": "{}" }}
"#,
        ctx.path_for_json(&addon1),
        ctx.path_for_json(&addon2)
    );
    ctx.create_botfile(&botfile);

    ctx.bot_cmd().arg("install").assert().success();

    assert!(ctx.addon_exists("addon1"), "addon1 should be installed");
    assert!(ctx.addon_exists("addon2"), "addon2 should be installed");
}

#[test]
fn test_install_preserves_addon_structure() {
    let ctx = TestContext::new();

    let local_addon_dir = ctx.create_mock_addon("test-addon", false);
    let subdir = local_addon_dir.join("scripts");
    fs::create_dir_all(&subdir).unwrap();
    fs::write(subdir.join("script.gd"), "extends Node\n").unwrap();

    let botfile = format!(
        r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
test-addon = {{ "path": "{}" }}
"#,
        ctx.path_for_json(&local_addon_dir)
    );
    ctx.create_botfile(&botfile);

    ctx.bot_cmd().arg("install").assert().success();

    let installed_script = ctx
        .addons_path()
        .join("test-addon")
        .join("scripts")
        .join("script.gd");
    assert!(
        installed_script.exists(),
        "Subdirectory structure should be preserved"
    );
}

#[test]
fn test_install_verbose() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("--verbose")
        .arg("install")
        .assert()
        .success();
}

#[test]
fn test_install_quiet() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("--quiet")
        .arg("install")
        .assert()
        .success();
}

#[test]
fn test_install_can_run_multiple_times() {
    let ctx = TestContext::new();

    let local_addon = ctx.create_mock_addon("test-addon", false);
    let botfile = format!(
        r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
test-addon = {{ "path": "{}" }}
"#,
        ctx.path_for_json(&local_addon)
    );
    ctx.create_botfile(&botfile);

    // First install
    ctx.bot_cmd().arg("install").assert().success();

    let installed_addon = ctx.addons_path().join("test-addon");
    assert!(installed_addon.exists(), "Addon should be installed");

    // Second install should also succeed
    ctx.bot_cmd().arg("install").assert().success();

    assert!(
        installed_addon.exists(),
        "Addon should still be installed after second run"
    );
}
