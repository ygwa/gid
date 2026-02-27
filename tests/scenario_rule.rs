use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test rule list with no rules
#[test]
fn test_rule_list_empty() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("No rules configured"));

    drop(home_dir);
}

// Test rule list with rules
#[test]
fn test_rule_list_with_rules() {
    let (config_path, home_dir) = setup_config_dir_with_rules();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("Configured Rules"))
        .stdout(predicate::str::contains("[Path]"))
        .stdout(predicate::str::contains("[Remote]"))
        .stdout(predicate::str::contains("Total 2 rules"));

    drop(home_dir);
}

// Test rule add with path type
#[test]
fn test_rule_add_path() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("add")
        .arg("--rule-type")
        .arg("path")
        .arg("-p")
        .arg("**/work/**")
        .arg("-i")
        .arg("work")
        .assert()
        .success()
        .stdout(predicate::str::contains("Added Path rule"))
        .stdout(predicate::str::contains("**/work/**"))
        .stdout(predicate::str::contains("[work]"));

    // Verify rule was added
    let config_content = fs::read_to_string(config_path.join("config.toml")).unwrap();
    assert!(config_content.contains("type = \"path\""));
    assert!(config_content.contains("**/work/**"));

    drop(home_dir);
}

// Test rule add with remote type
#[test]
fn test_rule_add_remote() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("add")
        .arg("--rule-type")
        .arg("remote")
        .arg("-p")
        .arg("github.com/company/*")
        .arg("-i")
        .arg("work")
        .assert()
        .success()
        .stdout(predicate::str::contains("Added Remote URL rule"))
        .stdout(predicate::str::contains("github.com/company/*"))
        .stdout(predicate::str::contains("[work]"));

    drop(home_dir);
}

// Test rule add with non-existent identity
#[test]
fn test_rule_add_invalid_identity() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("add")
        .arg("--rule-type")
        .arg("path")
        .arg("-p")
        .arg("**/test/**")
        .arg("-i")
        .arg("nonexistent")
        .assert()
        .failure()
        .stderr(predicate::str::contains("does not exist"));

    drop(home_dir);
}

// Test rule add with priority
#[test]
fn test_rule_add_with_priority() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("add")
        .arg("--rule-type")
        .arg("path")
        .arg("-p")
        .arg("**/important/**")
        .arg("-i")
        .arg("work")
        .arg("--priority")
        .arg("10")
        .assert()
        .success();

    // Verify rule was added with correct priority
    let config_content = fs::read_to_string(config_path.join("config.toml")).unwrap();
    assert!(config_content.contains("priority = 10"));

    drop(home_dir);
}

// Test rule test with no rules
#[test]
fn test_rule_test_no_rules() {
    let (config_path, home_dir) = setup_config_dir();

    // Create a temp git repo
    let repo_temp = TempDir::new().unwrap();
    git2::Repository::init(repo_temp.path()).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(repo_temp.path())
        .arg("rule")
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("No rules configured"));

    drop(home_dir);
}

// Test rule test with matching rule
#[test]
fn test_rule_test_matching() {
    let (config_path, home_dir) = setup_config_dir_with_rules();

    // Create a temp git repo
    let repo_temp = TempDir::new().unwrap();
    git2::Repository::init(repo_temp.path()).unwrap();

    // Create directory that matches rule
    let work_dir = repo_temp.path().join("work").join("project");
    fs::create_dir_all(&work_dir).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .current_dir(work_dir)
        .arg("rule")
        .arg("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("Test Rule Matching"))
        .stdout(predicate::str::contains("Matched Rules"))
        .stdout(predicate::str::contains("work"));

    drop(home_dir);
}

// Test rule remove out of range
#[test]
fn test_rule_remove_out_of_range() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("rule")
        .arg("remove")
        .arg("99")
        .assert()
        .failure()
        .stderr(predicate::str::contains("out of range"));

    drop(home_dir);
}

// Test rule help output
#[test]
fn test_rule_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("rule")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Manage rules"))
        .stdout(predicate::str::contains("add"))
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("remove"));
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

[[identities]]
id = "personal"
name = "Personal User"
email = "personal@example.com"

[[rules]]
type = "path"
pattern = "**/work/**"
identity = "work"
priority = 100

[[rules]]
type = "remote"
pattern = "github.com/test/*"
identity = "personal"
priority = 50
"#;
    fs::write(config_path.join("config.toml"), config_content).unwrap();

    (config_path, home_dir)
}
