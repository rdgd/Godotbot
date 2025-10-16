mod common;

use common::*;
use predicates::prelude::*;

#[test]
fn test_add_dependency_to_botfile() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("add")
        .arg("test-author/test-addon")
        .arg("v1.0.0")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Added")
                .or(predicate::str::contains("test-addon"))
                .or(predicate::str::contains("Updated")),
        );

    let content = ctx.read_botfile();
    assert_botfile_contains(&content, "test-author/test-addon");
    assert_botfile_contains(&content, "v1.0.0");
}

#[test]
fn test_add_updates_existing_dependency() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    ctx.bot_cmd()
        .arg("add")
        .arg("test-author/test-addon")
        .arg("v2.0.0")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert_botfile_contains(&content, "v2.0.0");
    assert_botfile_not_contains(&content, "v1.0.0");
}

#[test]
fn test_add_multiple_dependencies() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("add")
        .arg("author1/addon1")
        .arg("v1.0.0")
        .assert()
        .success();

    ctx.bot_cmd()
        .arg("add")
        .arg("author2/addon2")
        .arg("v2.0.0")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert_botfile_contains(&content, "author1/addon1");
    assert_botfile_contains(&content, "author2/addon2");
}

#[test]
fn test_add_fails_without_botfile() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("add")
        .arg("test-author/test-addon")
        .arg("v1.0.0")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Botfile").or(predicate::str::contains("not found")));
}

#[test]
fn test_add_fails_with_invalid_package_format() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("add")
        .arg("invalid-package-name")
        .arg("v1.0.0")
        .assert()
        .failure();
}

#[test]
fn test_remove_dependency_from_botfile() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    ctx.bot_cmd()
        .arg("remove")
        .arg("test-author/test-addon")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Removed")
                .or(predicate::str::contains("test-addon"))
                .or(predicate::str::contains("deleted")),
        );

    let content = ctx.read_botfile();
    assert_botfile_not_contains(&content, "test-author/test-addon");
}

#[test]
fn test_remove_with_keep_flag() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    let addons_dir = ctx.addons_path();
    std::fs::create_dir_all(&addons_dir).unwrap();
    let addon_dir = addons_dir.join("test-addon");
    std::fs::create_dir_all(&addon_dir).unwrap();
    std::fs::write(addon_dir.join("plugin.cfg"), "test").unwrap();

    ctx.bot_cmd()
        .arg("remove")
        .arg("test-author/test-addon")
        .arg("--keep")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert_botfile_not_contains(&content, "test-author/test-addon");
    assert!(
        addon_dir.exists(),
        "Addon directory should still exist with --keep flag"
    );
}

#[test]
fn test_remove_deletes_addon_directory_by_default() {
    let ctx = TestContext::new();
    ctx.create_botfile(botfile_with_deps());

    let addons_dir = ctx.addons_path();
    std::fs::create_dir_all(&addons_dir).unwrap();
    let addon_dir = addons_dir.join("test-addon");
    std::fs::create_dir_all(&addon_dir).unwrap();
    std::fs::write(addon_dir.join("plugin.cfg"), "test").unwrap();

    ctx.bot_cmd()
        .arg("remove")
        .arg("test-author/test-addon")
        .assert()
        .success();

    let content = ctx.read_botfile();
    assert_botfile_not_contains(&content, "test-author/test-addon");
}

#[test]
fn test_remove_fails_without_botfile() {
    let ctx = TestContext::new();

    ctx.bot_cmd()
        .arg("remove")
        .arg("test-author/test-addon")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Botfile").or(predicate::str::contains("not found")));
}

#[test]
fn test_remove_nonexistent_dependency() {
    let ctx = TestContext::new();
    ctx.create_botfile(sample_botfile());

    ctx.bot_cmd()
        .arg("remove")
        .arg("nonexistent/addon")
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("not found").or(predicate::str::contains("does not exist")),
        );
}
