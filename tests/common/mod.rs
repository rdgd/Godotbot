use assert_cmd::Command;
use assert_fs::TempDir;
use std::fs;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
pub struct TestContext {
    pub temp_dir: TempDir,
    pub cache_dir: TempDir,
    pub config_dir: TempDir,
}

#[allow(dead_code)]
impl TestContext {
    pub fn new() -> Self {
        Self {
            temp_dir: TempDir::new().unwrap(),
            cache_dir: TempDir::new().unwrap(),
            config_dir: TempDir::new().unwrap(),
        }
    }

    pub fn bot_cmd(&self) -> Command {
        let mut cmd = Command::cargo_bin("bot").unwrap();
        cmd.current_dir(self.temp_dir.path());
        cmd.env("HOME", self.config_dir.path());
        cmd.env("USERPROFILE", self.config_dir.path());
        cmd.env_remove("GITHUB_TOKEN");
        cmd
    }

    pub fn project_path(&self) -> &Path {
        self.temp_dir.path()
    }

    pub fn addons_path(&self) -> PathBuf {
        self.temp_dir.path().join("addons")
    }

    pub fn botfile_path(&self) -> PathBuf {
        self.temp_dir.path().join("Botfile")
    }

    pub fn create_botfile(&self, content: &str) {
        fs::write(self.botfile_path(), content).unwrap();
    }

    pub fn read_botfile(&self) -> String {
        fs::read_to_string(self.botfile_path()).unwrap()
    }

    pub fn botfile_exists(&self) -> bool {
        self.botfile_path().exists()
    }

    pub fn addon_exists(&self, addon_name: &str) -> bool {
        self.addons_path().join(addon_name).exists()
    }

    pub fn create_godot_project(&self) {
        let project_godot = self.temp_dir.path().join("project.godot");
        fs::write(
            project_godot,
            "[application]\nconfig/name=\"Test Project\"\n",
        )
        .unwrap();
    }

    pub fn create_mock_addon(&self, name: &str, with_botfile: bool) -> PathBuf {
        let addon_dir = self.temp_dir.path().join(name);
        fs::create_dir_all(&addon_dir).unwrap();

        let plugin_cfg = addon_dir.join("plugin.cfg");
        fs::write(
            plugin_cfg,
            format!(
                "[plugin]\nname=\"{}\"\ndescription=\"Test addon\"\nversion=\"1.0.0\"\n",
                name
            ),
        )
        .unwrap();

        let script_file = addon_dir.join(format!("{}.gd", name));
        fs::write(script_file, "extends Node\n").unwrap();

        if with_botfile {
            let botfile = addon_dir.join("Botfile");
            fs::write(
                botfile,
                "[package]\nname=\"test-package\"\nversion=\"1.0.0\"\n\n[deps]\n",
            )
            .unwrap();
        }

        addon_dir
    }

    /// Formats a path for use in JSON strings within Botfiles.
    /// Converts backslashes to forward slashes for cross-platform compatibility.
    pub fn path_for_json(&self, path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }

    pub fn create_tar_gz(&self, source_dir: &Path, output_name: &str) -> PathBuf {
        use flate2::Compression;
        use flate2::write::GzEncoder;
        use tar::Builder;

        let output_path = self.temp_dir.path().join(output_name);
        let tar_gz = fs::File::create(&output_path).unwrap();
        let enc = GzEncoder::new(tar_gz, Compression::default());
        let mut tar = Builder::new(enc);

        tar.append_dir_all(".", source_dir).unwrap();
        tar.finish().unwrap();

        output_path
    }

    pub fn config_path(&self) -> PathBuf {
        self.config_dir.path().join(".bot").join("config")
    }

    pub fn cache_path(&self) -> PathBuf {
        self.config_dir.path().join(".bot").join("cache")
    }
}

#[allow(dead_code)]
pub fn sample_botfile() -> &'static str {
    r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
"#
}

#[allow(dead_code)]
pub fn botfile_with_deps() -> &'static str {
    r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
test-author/test-addon = "v1.0.0"
"#
}

#[allow(dead_code)]
pub fn botfile_with_multiple_deps() -> &'static str {
    r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
author1/addon1 = "v1.0.0"
author2/addon2 = "v2.0.0"
author3/addon3 = "v1.5.0"
"#
}

#[allow(dead_code)]
pub fn botfile_with_local_dep() -> &'static str {
    r#"[package]
name = "test-project"
version = "0.1.0"

[deps]
path:../local-addon = "local"
"#
}

#[allow(dead_code)]
pub fn assert_botfile_contains(botfile_content: &str, expected: &str) {
    assert!(
        botfile_content.contains(expected),
        "Botfile does not contain expected content.\nExpected: {}\nActual: {}",
        expected,
        botfile_content
    );
}

#[allow(dead_code)]
pub fn assert_botfile_not_contains(botfile_content: &str, unexpected: &str) {
    assert!(
        !botfile_content.contains(unexpected),
        "Botfile contains unexpected content.\nUnexpected: {}\nActual: {}",
        unexpected,
        botfile_content
    );
}
