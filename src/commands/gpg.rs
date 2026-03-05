use anyhow::Result;
use colored::Colorize;

use crate::cli::GpgAction;
use crate::gpg::GpgManager;

/// Execute GPG management commands
pub fn execute(action: GpgAction) -> Result<()> {
    match action {
        GpgAction::List => list_keys(),
        GpgAction::Verify { key } => verify_key(&key),
        GpgAction::Status => status(),
    }
}

/// List available GPG keys
fn list_keys() -> Result<()> {
    let gpg = GpgManager::new();

    println!("{}", "GPG Keys:".cyan());

    if !gpg.is_available() {
        println!("  {} GPG is not installed or not available", "✗".red());
        return Ok(());
    }

    let keys = gpg.list_keys()?;

    if keys.is_empty() {
        println!("  {} No GPG keys found", "○".yellow());
    } else {
        for (i, k) in keys.iter().enumerate() {
            println!("  {}. {}", i + 1, k.key_id.yellow());
            println!("     {}", k.uid.dimmed());
            if let Some(email) = &k.email {
                println!("     📧 {}", email.green());
            }
            println!();
        }
    }

    println!("Total: {} key(s)", keys.len());

    Ok(())
}

/// Verify a GPG key exists
fn verify_key(key_input: &str) -> Result<()> {
    let gpg = GpgManager::new();

    println!("Verifying GPG key: {}", key_input.cyan());

    if !gpg.is_available() {
        println!("  {} GPG is not installed or not available", "✗".red());
        return Ok(());
    }

    // Try as key ID first
    let valid = gpg.verify_key(key_input)?;

    if valid {
        println!("  {} Key found and is valid", "✓".green());
    } else {
        // Try as email
        if let Some(k) = gpg.find_key_by_email(key_input)? {
            println!("  {} Key found by email", "✓".green());
            println!("     Key ID: {}", k.key_id.yellow());
            println!("     UID:    {}", k.uid.dimmed());
        } else {
            println!("  {} Key not found", "✗".red());
        }
    }

    Ok(())
}

/// Check GPG status
fn status() -> Result<()> {
    let gpg = GpgManager::new();

    println!("{}", "GPG Status:".cyan());

    if gpg.is_available() {
        println!("  {} GPG is available", "✓".green());

        let keys = gpg.list_keys()?;
        println!("  Available keys: {}", keys.len());
    } else {
        println!("  {} GPG is not installed or not available", "✗".red());
        println!();
        println!("To install GPG:");
        println!("  macOS: brew install gnupg");
        println!("  Linux: sudo apt install gnupg (Debian/Ubuntu)");
        println!("  Linux: sudo dnf install gnupg (Fedora)");
    }

    Ok(())
}
