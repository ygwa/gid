use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test doctor with no issues (configured correctly)
#[test]
fn test_doctor_no_issues() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo with correct identity
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set git config matching an identity
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Test User").unwrap();
    config.set_str("user.email", "work@example.com").unwrap();
    drop(config);

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("No issues found"))
        .stdout(predicate::str::contains("[work]"));

    drop(home_dir);
}

// Test doctor with identity mismatch (identity not in config)
#[test]
fn test_doctor_identity_mismatch() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo with different identity
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set git config NOT matching any identity
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Unknown User").unwrap();
    config.set_str("user.email", "unknown@example.com").unwrap();
    drop(config);

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("Found"))
        .stdout(predicate::str::contains("issues"));

    drop(home_dir);
}

// Test doctor with project config (.gid file)
#[test]
fn test_doctor_with_project_config() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo
    let repo_temp = TempDir::new().unwrap();
    git2::Repository::init(repo_temp.path()).unwrap();

    // Create .gid file
    fs::write(repo_temp.path().join(".gid"), "work\n").unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("Project Config"));

    drop(home_dir);
}

// Test doctor outside git repo
#[test]
fn test_doctor_outside_repo() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp dir (not a git repo)
    let temp_dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("not a Git repository"));

    drop(home_dir);
}

// Test doctor help
#[test]
fn test_doctor_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("doctor")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Check identity configuration"));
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
