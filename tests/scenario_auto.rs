use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test auto with project config (.gid file)
#[test]
fn test_auto_with_project_config() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set some default git config
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Old User").unwrap();
    config.set_str("user.email", "old@example.com").unwrap();
    drop(config);

    // Create .gid file in repo
    fs::write(repo_temp.path().join(".gid"), "work\n").unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("auto")
        .assert()
        .success()
        .stdout(predicate::str::contains("Using project config"))
        .stdout(predicate::str::contains("[work]"));

    // Verify identity was switched by reading .git/config file
    let git_config_content =
        fs::read_to_string(repo_temp.path().join(".git").join("config")).unwrap();
    assert!(git_config_content.contains("Test User"));
    assert!(git_config_content.contains("work@example.com"));

    drop(home_dir);
}

// Test auto with path rule matching
#[test]
fn test_auto_with_path_rule() {
    let (config_path, home_dir) = setup_config_dir_with_rules();

    // Create a temp git repo with a subdirectory matching the rule
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set some default git config
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Old User").unwrap();
    config.set_str("user.email", "old@example.com").unwrap();
    drop(config);

    // Create a subdirectory matching the rule pattern
    let work_dir = repo_temp.path().join("work").join("project");
    fs::create_dir_all(&work_dir).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(work_dir)
        .arg("auto")
        .assert()
        .success()
        .stdout(predicate::str::contains("Matched rule"))
        .stdout(predicate::str::contains("[work]"));

    // Verify identity was switched by reading .git/config file
    let git_config_content =
        fs::read_to_string(repo_temp.path().join(".git").join("config")).unwrap();
    assert!(git_config_content.contains("Test User"));
    assert!(git_config_content.contains("work@example.com"));

    drop(home_dir);
}

// Test auto with no rules configured
#[test]
fn test_auto_no_rules() {
    let (config_path, home_dir) = setup_empty_config_dir();

    // Create a temp git repo
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set some git config
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Current User").unwrap();
    config.set_str("user.email", "current@example.com").unwrap();
    drop(config);

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("auto")
        .assert()
        .success()
        .stdout(predicate::str::contains("No rules configured"));

    drop(home_dir);
}

// Test auto with no matching rules
#[test]
fn test_auto_no_matching_rules() {
    let (config_path, home_dir) = setup_config_dir_with_rules();

    // Create a temp git repo in a directory that doesn't match any rule
    let repo_temp = TempDir::new().unwrap();
    let repo = git2::Repository::init(repo_temp.path()).unwrap();

    // Set some git config
    let mut config = repo.config().unwrap();
    config.set_str("user.name", "Current User").unwrap();
    config.set_str("user.email", "current@example.com").unwrap();
    drop(config);

    // Create a directory that doesn't match the rules
    let other_dir = repo_temp.path().join("other").join("project");
    fs::create_dir_all(&other_dir).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(other_dir)
        .arg("auto")
        .assert()
        .success()
        .stdout(predicate::str::contains("No matching rules"));

    drop(home_dir);
}

// Test auto outside git repo
#[test]
fn test_auto_outside_repo() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp dir (not a git repo)
    let temp_dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(temp_dir.path())
        .arg("auto")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a Git repository"));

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

// Helper function to setup config directory with rules
fn setup_config_dir_with_rules() -> (std::path::PathBuf, TempDir) {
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

[[rules]]
type = "path"
pattern = "**/work/**"
identity = "work"
priority = 100

[[rules]]
type = "path"
pattern = "**/personal/**"
identity = "personal"
priority = 100
"#;
    fs::write(config_path.join("config.toml"), config_content).unwrap();

    (config_path, home_dir)
}

// Helper function to setup empty config directory
fn setup_empty_config_dir() -> (std::path::PathBuf, TempDir) {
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
