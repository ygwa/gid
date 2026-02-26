use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test add duplicate identity fails
#[test]
fn test_add_duplicate_identity() {
    let (config_path, home_dir) = setup_config_dir();

    // Try to add identity with same id as existing
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("add")
        .arg("-i")
        .arg("work")
        .arg("-n")
        .arg("Duplicate User")
        .arg("-e")
        .arg("duplicate@example.com")
        .assert()
        .failure()
        .stderr(predicate::str::contains("already exists"));

    drop(home_dir);
}

// Test add identity with invalid id format
#[test]
fn test_add_invalid_id_format() {
    let (config_path, home_dir) = setup_config_dir();

    // ID with special characters should fail
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("add")
        .arg("-i")
        .arg("invalid@id!")
        .arg("-n")
        .arg("Test User")
        .arg("-e")
        .arg("test@example.com")
        .assert()
        .failure()
        .stderr(predicate::str::contains("can only contain"));

    drop(home_dir);
}

// Test add identity with invalid email
#[test]
fn test_add_invalid_email() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("add")
        .arg("-i")
        .arg("testid")
        .arg("-n")
        .arg("Test User")
        .arg("-e")
        .arg("invalid-email")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid email"));

    drop(home_dir);
}

// Test add identity with empty name
#[test]
fn test_add_empty_name() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("add")
        .arg("-i")
        .arg("testid")
        .arg("-n")
        .arg("")
        .arg("-e")
        .arg("test@example.com")
        .assert()
        .failure();

    drop(home_dir);
}

// Test add help output
#[test]
fn test_add_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("add")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Add a new identity"))
        .stdout(predicate::str::contains("--id"))
        .stdout(predicate::str::contains("--name"))
        .stdout(predicate::str::contains("--email"));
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
