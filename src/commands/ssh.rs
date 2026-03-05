use anyhow::Result;
use colored::Colorize;
use std::path::PathBuf;

use crate::cli::SshAction;
use crate::ssh::SshManager;

/// Execute SSH management commands
pub fn execute(action: SshAction) -> Result<()> {
    match action {
        SshAction::List => list_keys(),
        SshAction::Add { key } => add_key(key),
        SshAction::Remove { key } => remove_key(key),
        SshAction::Status => status(),
        SshAction::Generate { name, email } => generate_key(&name, &email),
    }
}

/// List keys in ssh-agent
fn list_keys() -> Result<()> {
    let ssh = SshManager::new()?;

    println!("{}", "SSH Agent Keys:".cyan());

    if !ssh.is_agent_running() {
        println!("  {} ssh-agent is not running", "✗".red());
        return Ok(());
    }

    let keys = ssh.list_agent_keys()?;

    if keys.is_empty() {
        println!("  {} No keys loaded", "○".yellow());
    } else {
        for (i, key) in keys.iter().enumerate() {
            println!("  {}. {}", i + 1, key.dimmed());
        }
    }

    println!();
    println!("Total: {} key(s)", keys.len());

    Ok(())
}

/// Add key to ssh-agent
fn add_key(key: PathBuf) -> Result<()> {
    let ssh = SshManager::new()?;

    println!("Adding key to ssh-agent: {}", key.display().to_string().cyan());

    if !ssh.is_agent_running() {
        println!(
            "  {} ssh-agent is not running, attempting to start...",
            "⚠".yellow()
        );
    }

    ssh.add_to_agent(&key)?;

    println!("  {} Key added successfully", "✓".green());

    Ok(())
}

/// Remove key from ssh-agent
fn remove_key(key: PathBuf) -> Result<()> {
    let ssh = SshManager::new()?;

    println!("Removing key from ssh-agent: {}", key.display().to_string().cyan());

    ssh.remove_from_agent(&key)?;

    println!("  {} Key removed successfully", "✓".green());

    Ok(())
}

/// Check ssh-agent status
fn status() -> Result<()> {
    let ssh = SshManager::new()?;

    println!("{}", "ssh-agent Status:".cyan());

    if ssh.is_agent_running() {
        println!("  {} ssh-agent is running", "✓".green());

        let keys = ssh.list_agent_keys()?;
        println!("  Loaded keys: {}", keys.len());

        if !keys.is_empty() {
            println!();
            println!("Keys:");
            for key in &keys {
                println!("  • {}", key.dimmed());
            }
        }
    } else {
        println!("  {} ssh-agent is not running", "✗".red());
        println!();
        println!("To start ssh-agent:");
        println!("  eval \"$(ssh-agent -s)\"");
    }

    Ok(())
}

/// Generate new SSH key pair
fn generate_key(name: &str, email: &str) -> Result<()> {
    let ssh = SshManager::new()?;

    println!("Generating new SSH key pair...");
    println!("  Name: {}", name.cyan());
    println!("  Email: {}", email.cyan());

    let key_path = ssh.generate_key(name, email)?;

    println!();
    println!("  {} Key generated successfully", "✓".green());
    println!();
    println!("Private key: {}", key_path.display().to_string().green());
    println!(
        "Public key:  {}.pub",
        key_path.display().to_string().green()
    );
    println!();
    println!("Next steps:");
    println!("  1. Add to ssh-agent: ssh-add {}", key_path.display());
    println!("  2. Add public key to Git hosting service");

    Ok(())
}
