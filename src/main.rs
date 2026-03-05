mod audit;
mod cli;
mod commands;
mod config;
mod git;
mod gpg;
mod rules;
mod ssh;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use colored::control;
use config::Config;

/// 初始化颜色输出控制
fn init_color_output() {
    let config = Config::load().unwrap_or_default();
    if !config.settings.color_enabled() {
        control::set_override(false);
    }
}

fn main() -> Result<()> {
    // 初始化颜色输出控制
    init_color_output();

    let cli = Cli::parse();

    match cli.command {
        Commands::Switch { identity, global } => {
            commands::switch::execute(&identity, global)?;
        }
        Commands::List => {
            commands::list::execute()?;
        }
        Commands::Current => {
            commands::current::execute()?;
        }
        Commands::Add {
            id,
            name,
            email,
            description,
            ssh_key,
            gpg_key,
        } => {
            commands::add::execute(id, name, email, description, ssh_key, gpg_key)?;
        }
        Commands::Remove { identity } => {
            commands::remove::execute(&identity)?;
        }
        Commands::Edit => {
            commands::edit::execute()?;
        }
        Commands::Export { file } => {
            commands::export::execute(file)?;
        }
        Commands::Import { file } => {
            commands::import::execute(&file)?;
        }
        Commands::Rule { action } => {
            commands::rule::execute(action)?;
        }
        Commands::Doctor { fix } => {
            commands::doctor::execute(fix)?;
        }
        Commands::Auto => {
            commands::auto::execute()?;
        }
        Commands::Hook { action } => {
            commands::hook::execute(action)?;
        }
        Commands::Audit { path, fix } => {
            commands::audit::execute(path, fix)?;
        }
        Commands::FixCommit {
            commit,
            identity,
            range,
            yes,
        } => {
            commands::fix_commit::execute(&commit, identity, range, yes)?;
        }
        Commands::Completions { shell } => {
            commands::completions::execute(shell)?;
        }
        Commands::Ssh { action } => {
            commands::ssh::execute(action)?;
        }
        Commands::Gpg { action } => {
            commands::gpg::execute(action)?;
        }
    }

    Ok(())
}
