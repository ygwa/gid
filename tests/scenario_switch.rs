use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

mod common;

// Test switch command with local (repository-level) configuration
#[test]
fn test_switch_local_identity() {
    // Setup: create temp config and git repo
    let (config_path, home_dir) = setup_config_dir();
    let (temp_dir, _repo) = common::setup_repo();

    // Run switch command
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("switch")
        .arg("work")
        .assert()
        .success()
        .stdout(predicate::str::contains("Switched to project identity"))
        .stdout(predicate::str::contains("[work]"));

    // Verify git config was set locally
    let git_config_path = temp_dir.path().join(".git").join("config");
    let config_content = fs::read_to_string(git_config_path).unwrap();
    assert!(config_content.contains("Test User"));
    assert!(config_content.contains("work@example.com"));

    // Cleanup
    drop(home_dir);
}

// Test switch command with global configuration
#[test]
fn test_switch_global_identity() {
    // Setup: create temp config
    let (config_path, home_dir) = setup_config_dir();

    // Run switch command with --global
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("switch")
        .arg("-g")
        .arg("personal")
        .assert()
        .success()
        .stdout(predicate::str::contains("Switched to global identity"))
        .stdout(predicate::str::contains("[personal]"));

    // Cleanup
    drop(home_dir);
}

// Test switch to non-existent identity
#[test]
fn test_switch_nonexistent_identity() {
    // Setup: create temp config
    let (config_path, home_dir) = setup_config_dir();

    // Run switch command with non-existent identity
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("switch")
        .arg("nonexistent")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));

    // Cleanup
    drop(home_dir);
}

// Test switch without config file
#[test]
fn test_switch_no_config() {
    // Setup: create temp dir without config
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("config");
    fs::create_dir_all(&config_path).unwrap();

    // Create a git repo
    let repo_temp = TempDir::new().unwrap();
    git2::Repository::init(repo_temp.path()).unwrap();

    // Run switch command
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("switch")
        .arg("work")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

// Test switch outside git repo without --global
#[test]
fn test_switch_local_requires_repo() {
    // Setup: create temp config
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp dir (not a git repo)
    let temp_dir = TempDir::new().unwrap();

    // Run switch command without --global
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("switch")
        .arg("work")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a Git repository"));

    // Cleanup
    drop(home_dir);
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
