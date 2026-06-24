use crate::contracts::extractor::ContractExtractor;
use crate::db::contract_registry::ContractRegistry;
use crate::engine::project::Project;
use anyhow::{bail, Result};
use clap::Args;

#[derive(Args)]
pub struct LockArgs {
    /// Skip confirmation prompt.
    #[arg(long)]
    pub force: bool,
    /// Specify which phase to lock.
    #[arg(long)]
    pub phase: Option<u32>,
    /// Show what would be locked without executing.
    #[arg(long)]
    pub dry_run: bool,
}

pub fn run(args: LockArgs) -> Result<()> {
    let mut project = Project::discover_current()?;
    let phase = args.phase.unwrap_or(project.config.phase);
    if !args.force && !args.dry_run {
        eprintln!("Locking phase {phase}. Pass --force to confirm.");
        bail!("confirmation required");
    }

    let registry = ContractRegistry::open(&project.db_path())?;
    registry.initialize_schema()?;
    let files = project.source_files()?;
    let contracts =
        ContractExtractor::default().extract_from_files(&project.root, &files, phase)?;

    if args.dry_run {
        println!(
            "Would lock phase {phase}: {} files, {} contracts",
            files.len(),
            contracts.len()
        );
        return Ok(());
    }

    registry.record_files(&project.root, &files, phase, false)?;
    registry.upsert_contracts(&contracts)?;
    registry.record_transition(
        phase.saturating_sub(1),
        phase + 1,
        files.len() as i64,
        contracts.len() as i64,
    )?;

    project.config.lock_phase(phase);
    project.config.phase = phase + 1;
    project.save_config()?;
    project.write_contracts_snapshot(&contracts)?;

    println!(
        "Locked phase {phase}: froze {} files, extracted {} contracts, advanced to phase {}",
        files.len(),
        contracts.len(),
        project.config.phase
    );
    Ok(())
}
