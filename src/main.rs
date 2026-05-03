mod cli;
mod commands;
mod config;
mod error;
mod interactive;
mod mark;
mod shell;
mod store;

use anyhow::Result;
use cli::Cli;
use clap::Parser;
use store::Store;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let mut store = Store::load()?;

    match cli.command {
        cli::Commands::Add { name, path } => {
            commands::add_mark(&mut store, &name, path.as_deref())?;
        }
        cli::Commands::Go { name } => {
            commands::go_to_mark(&mut store, name.as_deref())?;
        }
        cli::Commands::Open { name } => {
            commands::open_in_filemanager(&store, name.as_deref())?;
        }
        cli::Commands::Back => {
            commands::go_back(&store)?;
        }
        cli::Commands::List => {
            commands::list_marks(&store);
        }
        cli::Commands::Remove { name, force } => {
            commands::remove_mark(&mut store, &name, force)?;
        }
        cli::Commands::Edit => {
            commands::edit_config()?;
        }
        cli::Commands::Import { path } => {
            commands::import_marks(&mut store, &path)?;
        }
        cli::Commands::Export { path } => {
            commands::export_marks(&store, path.as_deref())?;
        }
        cli::Commands::Clean { dry_run } => {
            commands::clean_marks(&mut store, dry_run)?;
        }
        cli::Commands::ShellIntegration { shell } => {
            commands::shell_integration(shell.as_deref())?;
        }
    }

    Ok(())
}
