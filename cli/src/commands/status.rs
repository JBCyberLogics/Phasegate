use crate::db::contract_registry::ContractRegistry;
use crate::engine::autodetect;
use crate::engine::project::Project;
use anyhow::Result;
use clap::Args;

#[derive(Args)]
pub struct StatusArgs {
    /// Emit machine-readable JSON.
    #[arg(long)]
    pub json: bool,
}

pub fn run(args: StatusArgs) -> Result<()> {
    let project = Project::discover_current()?;
    let registry = ContractRegistry::open(&project.db_path())?;
    registry.initialize_schema()?;
    let stats = registry.stats()?;
    let detection = autodetect::detect(&project.config);

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "project": project.config.project,
                "phase": project.config.phase,
                "contracts": stats.contracts,
                "files": stats.files,
                "frozen_files": stats.frozen_files,
                "recent_hallucinations": stats.recent_hallucinations,
                "auto_detect": detection
            }))?
        );
    } else {
        println!("Project: {}", project.config.project);
        println!("Phase: {}", project.config.phase);
        println!("Contracts: {}", stats.contracts);
        println!("Files tracked: {}", stats.files);
        println!("Frozen files: {}", stats.frozen_files);
        println!("Recent hallucinations: {}", stats.recent_hallucinations);
        println!("Detected agent: {}", detection.selected_agent);
        println!("Detected model: {}", detection.selected_model);
        if let Some(provider) = detection.detected_provider {
            println!("Detected provider: {provider}");
        }
        if let Some(endpoint) = detection.detected_endpoint {
            println!("Detected endpoint: {endpoint}");
        }
    }
    Ok(())
}
