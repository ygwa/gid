use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

// Test export to file
#[test]
fn test_export_to_file() {
    let (config_path, home_dir) = setup_config_dir();

    let export_file = home_dir.path().join("exported.toml");

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("export")
        .arg(export_file.to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("配置已导出"));

    // Verify export file exists
    assert!(export_file.exists());

    // Verify content
    let content = fs::read_to_string(&export_file).unwrap();
    assert!(content.contains("work"));
    assert!(content.contains("personal"));

    drop(home_dir);
}

// Test export to default file
#[test]
fn test_export_default() {
    let (config_path, home_dir) = setup_config_dir();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("export")
        .assert()
        .success()
        .stdout(predicate::str::contains("配置已导出"));

    drop(home_dir);
}

// Test import from file
#[test]
fn test_import_from_file() {
    let (_config_path, _home_dir) = setup_config_dir();
    let import_temp = TempDir::new().unwrap();
    let import_file = import_temp.path().join("import.toml");

    // Create import file
    let import_content = r#"
[[identities]]
id = "imported"
name = "Imported User"
email = "imported@example.com"
"#;
    fs::write(&import_file, import_content).unwrap();

    // Create new config dir for import
    let new_config_path = TempDir::new().unwrap();
    let new_config_dir = new_config_path.path().join(".config/gid");
    fs::create_dir_all(&new_config_dir).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", new_config_dir.to_str().unwrap())
        .arg("import")
        .arg(import_file.to_str().unwrap())
        .assert()
        .success()
        .stdout(predicate::str::contains("Configuration imported"));

    // Verify identity was imported
    let config_content = fs::read_to_string(new_config_dir.join("config.toml")).unwrap();
    assert!(config_content.contains("imported"));
    assert!(config_content.contains("Imported User"));
}

// Test import from non-existent file
#[test]
fn test_import_nonexistent_file() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join(".config/gid");
    fs::create_dir_all(&config_path).unwrap();

    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.env("GID_CONFIG_DIR", config_path.to_str().unwrap())
        .arg("import")
        .arg("/nonexistent/file.toml")
        .assert()
        .failure()
        .stderr(predicate::str::contains("File not found"));
}

// Test export help
#[test]
fn test_export_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("export")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Export configuration"));
}

// Test import help
#[test]
fn test_import_help() {
    let mut cmd = Command::cargo_bin("gid").unwrap();
    cmd.arg("import")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Import configuration"));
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
