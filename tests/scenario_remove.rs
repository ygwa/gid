use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test remove non-existent identity
#[test]
fn test_remove_nonexistent_identity() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("remove")
        .arg("nonexistent")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));

    drop(home_dir);
}

// Test remove help output
#[test]
fn test_remove_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("remove")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Remove an identity"))
        .stdout(predicate::str::contains("Identity ID to remove"));
}

// Helper function to setup config directory with test identities
fn setup_config_dir() -> (std::path::PathBuf, TempDir) {
    let home_dir = TempDir::new().unwrap();
    let config_path = home_dir.path().join(".config/gid");
    fs::create_dir_all(&config_path).unwrap();

    let config_content = r#"
[[identities]]
id = "work"
name = "Test User"
email = "work@example.com"
description = "Work identity"

[[identities]]
id = "personal"
name = "Personal User"
email = "personal@example.com"
description = "Personal identity"
"#;
    fs::write(config_path.join("config.toml"), config_content).unwrap();

    (config_path, home_dir)
}
