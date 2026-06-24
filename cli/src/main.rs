mod commands;
mod context;
mod contracts;
mod db;
mod engine;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "phasegate")]
#[command(
    version,
    about = "Immutable phase gates for LLM-assisted software projects"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize PhaseGate in a project directory.
    Init(commands::init::InitArgs),
    /// Verify one file against current phase contracts.
    Verify(commands::verify::VerifyArgs),
    /// Freeze current phase, extract contracts, and advance.
    Lock(commands::lock::LockArgs),
    /// Start the file watcher daemon loop.
    Watch(commands::watch::WatchArgs),
    /// Show current phase and registry statistics.
    Status(commands::status::StatusArgs),
    /// Get or set project configuration values.
    Config(commands::config::ConfigArgs),
}

fn main() {
    if let Err(err) = run() {
        eprintln!("phasegate: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Init(args) => commands::init::run(args),
        Command::Verify(args) => commands::verify::run(args),
        Command::Lock(args) => commands::lock::run(args),
        Command::Watch(args) => commands::watch::run(args),
        Command::Status(args) => commands::status::run(args),
        Command::Config(args) => commands::config::run(args),
    }
}

pub(crate) fn current_dir() -> Result<PathBuf> {
    std::env::current_dir().map_err(Into::into)
}
