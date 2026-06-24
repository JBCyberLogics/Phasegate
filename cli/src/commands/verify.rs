use crate::db::contract_registry::ContractRegistry;
use crate::engine::project::Project;
use crate::engine::verifier::{VerificationOptions, Verifier};
use anyhow::{bail, Result};
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct VerifyArgs {
    /// File to verify.
    pub filepath: PathBuf,
    /// Override current phase for this verification.
    #[arg(long)]
    pub phase: Option<u32>,
    /// Emit machine-readable JSON.
    #[arg(long)]
    pub json: bool,
    /// Enable semantic similarity checks.
    #[arg(long)]
    pub strict: bool,
}

pub fn run(args: VerifyArgs) -> Result<()> {
    if !args.filepath.exists() {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "passed": false,
                    "errors": [{"line": null, "severity": "error", "message": "File not found"}]
                }))?
            );
        } else {
            eprintln!("File not found: {}", args.filepath.display());
        }
        std::process::exit(2);
    }

    let project = Project::discover_from(&args.filepath)?;
    let registry = ContractRegistry::open(&project.db_path())?;
    registry.initialize_schema()?;
    let phase = args.phase.unwrap_or(project.config.phase);
    let verifier = Verifier::new(project, registry);
    let result = verifier.verify_file(
        &args.filepath,
        VerificationOptions {
            phase,
            strict: args.strict,
        },
    )?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else if result.passed {
        println!("PASS {}", args.filepath.display());
    } else {
        for issue in &result.issues {
            let line = issue
                .line
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_string());
            println!(
                "{}:{}: {}: {}",
                args.filepath.display(),
                line,
                issue.severity,
                issue.message
            );
            if let Some(suggestion) = &issue.suggestion {
                println!("  suggestion: {suggestion}");
            }
        }
    }

    if result.passed {
        Ok(())
    } else {
        bail!("verification failed")
    }
}
