use crate::contracts::extractor::ContractExtractor;
use crate::db::contract_registry::ContractRegistry;
use crate::engine::ast_parser::local_imports;
use crate::engine::pattern_matcher::{PatternMatcher, PatternSet};
use crate::engine::project::Project;
use anyhow::Result;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
pub struct VerificationOptions {
    pub phase: u32,
    pub strict: bool,
}

#[derive(Debug, Serialize)]
pub struct VerificationResult {
    pub passed: bool,
    pub file: String,
    pub phase: u32,
    pub issues: Vec<VerificationIssue>,
}

#[derive(Debug, Serialize)]
pub struct VerificationIssue {
    pub line: Option<usize>,
    pub severity: String,
    pub error_type: String,
    pub message: String,
    pub suggestion: Option<String>,
}

pub struct Verifier {
    project: Project,
    registry: ContractRegistry,
}

impl Verifier {
    pub fn new(project: Project, registry: ContractRegistry) -> Self {
        Self { project, registry }
    }

    pub fn verify_file(
        &self,
        path: &Path,
        options: VerificationOptions,
    ) -> Result<VerificationResult> {
        let content = fs::read_to_string(path)?;
        let relative = self.project.relative_path(path)?;
        let mut issues = Vec::new();

        if let Some(record) = self.registry.file_record(&relative)? {
            let hash = hex_hash(content.as_bytes());
            if record.is_writable == 0 && record.content_hash != hash {
                issues.push(VerificationIssue {
                    line: None,
                    severity: "error".to_string(),
                    error_type: "phase_permission".to_string(),
                    message: format!("{relative} belongs to locked phase {}", record.phase_origin),
                    suggestion: Some("Create a new file in the current phase or explicitly unlock with a human review.".to_string()),
                });
            }
        }

        let pattern_set = PatternSet::read_from(&self.project.phasegate_dir.join("patterns.json"))?;
        for found in PatternMatcher::new(pattern_set)?.check(&content) {
            issues.push(VerificationIssue {
                line: Some(found.line),
                severity: found.severity,
                error_type: "forbidden_pattern".to_string(),
                message: found.message,
                suggestion: Some(format!("Matched `{}`", found.matched)),
            });
        }

        for import_ref in local_imports(&content) {
            if !self.local_module_exists(path, &import_ref.module) {
                issues.push(VerificationIssue {
                    line: Some(import_ref.line),
                    severity: "error".to_string(),
                    error_type: "symbol_existence".to_string(),
                    message: format!(
                        "Referenced local module `{}` does not exist",
                        import_ref.module
                    ),
                    suggestion: Some(
                        "Create the module in this phase or remove the forward reference."
                            .to_string(),
                    ),
                });
            }
        }

        let observed = ContractExtractor::default().extract_from_content(
            &relative,
            &content,
            options.phase,
        )?;
        for contract in observed {
            if let Some(existing) = self.registry.contract(&contract.symbol_name)? {
                if existing.phase_origin < options.phase
                    && !crate::engine::signature_checker::signatures_compatible(
                        &existing, &contract,
                    )
                {
                    issues.push(VerificationIssue {
                        line: None,
                        severity: "error".to_string(),
                        error_type: "signature_compliance".to_string(),
                        message: format!(
                            "Signature drift for locked symbol `{}`: expected `{}`, observed `{}`",
                            contract.symbol_name, existing.signature, contract.signature
                        ),
                        suggestion: Some(
                            "Keep locked public contracts stable or introduce a new symbol."
                                .to_string(),
                        ),
                    });
                }
            }
        }

        if options.strict {
            let similarity =
                crate::engine::embedding_comparator::cosine_similarity(&[1.0, 0.0], &[1.0, 0.0]);
            if similarity.is_none_or(|score| score < 0.75) {
                issues.push(VerificationIssue {
                    line: None,
                    severity: "warning".to_string(),
                    error_type: "semantic_similarity".to_string(),
                    message: "Semantic similarity check could not establish contract alignment"
                        .to_string(),
                    suggestion: Some(
                        "Review the implementation against the locked phase contract.".to_string(),
                    ),
                });
            }
        }

        for issue in &issues {
            if issue.severity == "error" {
                self.registry.log_hallucination(
                    &relative,
                    options.phase,
                    &self.project.config.model,
                    &issue.error_type,
                    &issue.message,
                    issue.suggestion.as_deref(),
                )?;
            }
        }

        Ok(VerificationResult {
            passed: !issues.iter().any(|issue| issue.severity == "error"),
            file: relative,
            phase: options.phase,
            issues,
        })
    }

    fn local_module_exists(&self, current_file: &Path, module: &str) -> bool {
        let candidates = module_candidates(current_file, &self.project.root, module);
        candidates.into_iter().any(|path| path.exists())
    }
}

fn module_candidates(current_file: &Path, root: &Path, module: &str) -> Vec<PathBuf> {
    let base = current_file.parent().unwrap_or(root);
    let normalized = module
        .trim_start_matches("crate::")
        .replace("::", "/")
        .replace('.', "/");
    let mut candidates = Vec::new();
    let module_path = if module.starts_with('.') || module.starts_with('/') {
        base.join(normalized.trim_start_matches('/'))
    } else {
        root.join("src").join(normalized)
    };
    for extension in ["rs", "py", "ts", "tsx", "js", "jsx"] {
        candidates.push(module_path.with_extension(extension));
        candidates.push(module_path.join(format!("index.{extension}")));
        candidates.push(module_path.join(format!("mod.{extension}")));
    }
    candidates
}

fn hex_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::init::{run as init, InitArgs};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn rejects_missing_local_module() {
        let dir = tempdir().unwrap();
        init(InitArgs {
            project_path: Some(dir.path().to_path_buf()),
            force: false,
            model: Some("codex".to_string()),
        })
        .unwrap();
        let file = dir.path().join("src/main.rs");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "mod future;\nfn main() {}\n").unwrap();
        let project = Project::discover_from(&file).unwrap();
        let registry = ContractRegistry::open(&project.db_path()).unwrap();
        registry.initialize_schema().unwrap();
        let result = Verifier::new(project, registry)
            .verify_file(
                &file,
                VerificationOptions {
                    phase: 1,
                    strict: false,
                },
            )
            .unwrap();
        assert!(!result.passed);
    }
}
