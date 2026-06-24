use crate::db::contract_registry::ContractRegistry;
use crate::engine::autodetect;
use crate::engine::config::{PhaseConfig, PhaseInfo};
use anyhow::{bail, Context, Result};
use clap::Args;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Args)]
pub struct InitArgs {
    /// Project directory to initialize.
    pub project_path: Option<PathBuf>,
    /// Overwrite an existing .phasegate directory.
    #[arg(long)]
    pub force: bool,
    /// Default LLM model.
    #[arg(long)]
    pub model: Option<String>,
}

pub fn run(args: InitArgs) -> Result<()> {
    let project_path = args.project_path.unwrap_or_else(|| PathBuf::from("."));
    let root = project_path
        .canonicalize()
        .or_else(|_| {
            fs::create_dir_all(&project_path)?;
            project_path.canonicalize()
        })
        .context("resolve project path")?;

    let phasegate_dir = root.join(".phasegate");
    if phasegate_dir.exists() && !args.force {
        bail!(
            "{} already exists; pass --force to reinitialize",
            phasegate_dir.display()
        );
    }

    fs::create_dir_all(&phasegate_dir)?;
    let mut config = PhaseConfig::new(
        root.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("my-app")
            .to_string(),
        args.model.unwrap_or_else(|| "auto".to_string()),
        default_phases(),
    );
    if config.model == "auto" {
        config.model = autodetect::detect(&config).selected_model;
    }
    config.write_to(&phasegate_dir.join("config.yaml"))?;

    fs::write(
        phasegate_dir.join("contracts.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "version": "1.0",
            "extracted_at": null,
            "symbols": {},
            "forbidden_patterns": [],
            "architecture_rules": []
        }))?,
    )?;
    fs::write(
        phasegate_dir.join("embeddings.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "model": "all-MiniLM-L6-v2",
            "dimensions": 384,
            "vectors": {}
        }))?,
    )?;
    fs::write(
        phasegate_dir.join("patterns.json"),
        serde_json::to_string_pretty(&crate::engine::pattern_matcher::PatternSet::default())?,
    )?;

    let registry = ContractRegistry::open(&phasegate_dir.join("phasegate.db"))?;
    registry.initialize_schema()?;

    println!("Initialized PhaseGate at {}", phasegate_dir.display());
    Ok(())
}

fn default_phases() -> BTreeMap<u32, PhaseInfo> {
    [
        (1, "Architecture"),
        (2, "Skeleton & API"),
        (3, "Core Logic"),
        (4, "Optimization"),
        (5, "Production"),
    ]
    .into_iter()
    .map(|(id, name)| {
        (
            id,
            PhaseInfo {
                name: name.to_string(),
                locked: false,
            },
        )
    })
    .collect()
}
