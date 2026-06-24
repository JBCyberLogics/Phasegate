use crate::contracts::extractor::Contract;
use crate::engine::config::PhaseConfig;
use anyhow::{bail, Context, Result};
use ignore::WalkBuilder;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Project {
    pub root: PathBuf,
    pub phasegate_dir: PathBuf,
    pub config: PhaseConfig,
}

impl Project {
    pub fn discover_current() -> Result<Self> {
        Self::discover_from(&crate::current_dir()?)
    }

    pub fn discover_from(path: &Path) -> Result<Self> {
        let mut current = if path.is_file() {
            path.parent().unwrap_or(path).to_path_buf()
        } else {
            path.to_path_buf()
        };
        if !current.exists() {
            current = current
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."));
        }
        let mut current = current.canonicalize()?;
        loop {
            let phasegate_dir = current.join(".phasegate");
            let config_path = phasegate_dir.join("config.yaml");
            if config_path.exists() {
                let config = PhaseConfig::read_from(&config_path)?;
                return Ok(Self {
                    root: current,
                    phasegate_dir,
                    config,
                });
            }
            if !current.pop() {
                bail!("no .phasegate/config.yaml found; run phasegate init first");
            }
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.phasegate_dir.join("phasegate.db")
    }

    pub fn config_path(&self) -> PathBuf {
        self.phasegate_dir.join("config.yaml")
    }

    pub fn save_config(&self) -> Result<()> {
        self.config.write_to(&self.config_path())
    }

    pub fn source_files(&self) -> Result<Vec<PathBuf>> {
        let files = WalkBuilder::new(&self.root)
            .hidden(false)
            .filter_entry(|entry| {
                let name = entry.file_name().to_string_lossy();
                !matches!(
                    name.as_ref(),
                    ".phasegate" | ".git" | "target" | "node_modules" | "dist" | "build"
                )
            })
            .build()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().map(|ft| ft.is_file()).unwrap_or(false))
            .map(|entry| entry.into_path())
            .collect();
        Ok(files)
    }

    pub fn relative_path(&self, path: &Path) -> Result<String> {
        let absolute = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        Ok(absolute
            .strip_prefix(&self.root)
            .unwrap_or(&absolute)
            .to_string_lossy()
            .replace('\\', "/"))
    }

    pub fn write_contracts_snapshot(&self, contracts: &[Contract]) -> Result<()> {
        let mut symbols = serde_json::Map::new();
        for contract in contracts {
            symbols.insert(
                contract.symbol_name.clone(),
                json!({
                    "type": contract.symbol_type,
                    "file_path": contract.file_path,
                    "phase_origin": contract.phase_origin,
                    "signature": contract.signature,
                    "params": contract.params,
                    "returns": contract.returns_type,
                    "hash": contract.hash
                }),
            );
        }
        fs::write(
            self.phasegate_dir.join("contracts.json"),
            serde_json::to_string_pretty(&json!({
                "version": "1.0",
                "extracted_at": chrono::Utc::now().to_rfc3339(),
                "symbols": symbols,
                "forbidden_patterns": [],
                "architecture_rules": []
            }))?,
        )
        .context("write contracts snapshot")
    }
}
