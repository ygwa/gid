use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

// Test hook install help
#[test]
fn test_hook_install_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("hook")
        .arg("install")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Install Git hook"));
}

// Test hook uninstall help
#[test]
fn test_hook_uninstall_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("hook")
        .arg("uninstall")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Uninstall Git hook"));
}

// Test hook status without repo - shows message instead of error
#[test]
fn test_hook_status_no_repo() {
    let temp_dir = TempDir::new().unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.current_dir(temp_dir.path())
        .arg("hook")
        .arg("status")
        .assert()
        .success()
        .stdout(predicate::str::contains("Not in a Git repository"));
}

// Test hook help
#[test]
fn test_hook_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("hook")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Manage Git hooks"))
        .stdout(predicate::str::contains("install"))
        .stdout(predicate::str::contains("uninstall"))
        .stdout(predicate::str::contains("status"));
}
