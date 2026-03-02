use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

mod common;

// Test audit on single repository
#[test]
fn test_audit_single_repo() {
    // Setup: create temp config and git repo with commits
    let (config_path, home_dir) = setup_config_dir();
    let (temp_dir, repo) = common::setup_repo();

    // Create commits
    common::create_commit(&repo, "Initial commit");
    common::create_commit(&repo, "Second commit");

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("audit")
        .assert()
        .success()
        .stdout(predicate::str::contains("Auditing Git commit history"))
        .stdout(predicate::str::contains("Total Commits: 2"));

    drop(home_dir);
}

// Test audit on directory with multiple repos
#[test]
fn test_audit_directory() {
    // Setup: create temp config
    let (config_path, home_dir) = setup_config_dir();

    // Create temp directory with multiple repos
    let temp_dir = TempDir::new().unwrap();

    // Create repo 1
    let repo1_dir = temp_dir.path().join("repo1");
    let repo1 = git2::Repository::init(&repo1_dir).unwrap();
    let mut config1 = repo1.config().unwrap();
    config1.set_str("user.name", "Test User").unwrap();
    config1.set_str("user.email", "test@example.com").unwrap();
    drop(config1);
    common::create_commit(&repo1, "Commit in repo1");

    // Create repo 2
    let repo2_dir = temp_dir.path().join("repo2");
    let repo2 = git2::Repository::init(&repo2_dir).unwrap();
    let mut config2 = repo2.config().unwrap();
    config2.set_str("user.name", "Test User").unwrap();
    config2.set_str("user.email", "test@example.com").unwrap();
    drop(config2);
    common::create_commit(&repo2, "Commit in repo2");

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("audit")
        .assert()
        .success()
        .stdout(predicate::str::contains("repositories"));

    drop(home_dir);
}

// Test audit on non-git directory
#[test]
fn test_audit_non_git_directory() {
    let (config_path, home_dir) = setup_config_dir();

    // Create temp dir without git
    let temp_dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("audit")
        .assert()
        .success()
        .stdout(predicate::str::contains("No Git repository found"));

    drop(home_dir);
}

// Test audit with fix flag
#[test]
fn test_audit_with_fix() {
    // Setup: create temp config and git repo
    let (config_path, home_dir) = setup_config_dir();
    let (temp_dir, repo) = common::setup_repo();

    // Create commits
    common::create_commit(&repo, "Initial commit");

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("audit")
        .arg("--fix")
        .assert()
        .success()
        .stdout(predicate::str::contains("Automatic fix does not support"));

    drop(home_dir);
}

// Test audit help
#[test]
fn test_audit_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("audit")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Audit identity information"));
}

// Test audit with path argument
#[test]
fn test_audit_with_path() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Test User").unwrap();
    config.set_str("user.email", "test@example.com").unwrap();
    drop(config);

    common::create_commit(&repo, "Initial commit");

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("audit")
        .arg("--path")
        .arg(repo_temp.path().to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("Auditing Git commit history"));

    drop(home_dir);
}

// Helper function to setup config directory
fn setup_config_dir() -> (std::path::PathBuf, TempDir) {
    let home_dir = TempDir::new().unwrap();
    let config_path = home_dir.path().join(".config/gid");
    fs::create_dir_all(&config_path).unwrap();

    let config_content = r#"
[[identities]]
id = "work"
name = "Test User"
email = "work@example.com"
"#;
    fs::write(config_path.join("config.toml"), config_content).unwrap();

    (config_path, home_dir)
}
