use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test list command with identities
#[test]
fn test_list_with_identities() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("[work]"))
        .stdout(predicate::str::contains("[personal]"))
        .stdout(predicate::str::contains("Test User"))
        .stdout(predicate::str::contains("Personal User"))
        .stdout(predicate::str::contains("Total 2 identities"));

    drop(home_dir);
}

// Test list command with no identities
#[test]
fn test_list_empty() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join(".config/gid");
    fs::create_dir_all(&config_path).unwrap();

    // Create empty config
    fs::write(config_path.join("config.toml"), "").unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("No identities configured"));
}

// Test list command without config file
#[test]
fn test_list_no_config() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join(".config/gid");
    fs::create_dir_all(&config_path).unwrap();

    // Don't create config file

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("No identities configured"));
}

// Test current command with configured identity
#[test]
fn test_current_with_identity() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo with identity configured
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set git config
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Test User").unwrap();
    config.set_str("user.email", "work@example.com").unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("current")
        .assert()
        .success()
        .stdout(predicate::str::contains("Current Git Identity"))
        .stdout(predicate::str::contains("Test User"))
        .stdout(predicate::str::contains("work@example.com"))
        .stdout(predicate::str::contains("Identity ID:"))
        .stdout(predicate::str::contains("[work]"));

    drop(home_dir);
}

// Test current command - verify it runs and shows current git identity
#[test]
fn test_current_no_git_config() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo without identity configured
    let repo_temp = TempDir::new().unwrap();
    git2::Repository::init(repo_temp.path()).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("current")
        .assert()
        .success()
        .stdout(predicate::str::contains("Current Git Identity"));

    drop(home_dir);
}

// Test current command outside git repo
#[test]
fn test_current_outside_repo() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp dir (not a git repo)
    let temp_dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("current")
        .assert()
        .success()
        .stdout(predicate::str::contains("Current Git Identity"));

    drop(home_dir);
}

// Test current command with unknown identity (not in config)
#[test]
fn test_current_unknown_identity() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo with unknown identity
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set git config with unknown identity
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Unknown User").unwrap();
    config.set_str("user.email", "unknown@example.com").unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("current")
        .assert()
        .success()
        .stdout(predicate::str::contains("Unknown User"))
        .stdout(predicate::str::contains("unknown@example.com"))
        .stdout(predicate::str::contains("No configured identity matched"));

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
