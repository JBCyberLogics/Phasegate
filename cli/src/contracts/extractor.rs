use anyhow::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub symbol_name: String,
    pub symbol_type: String,
    pub file_path: String,
    pub phase_origin: u32,
    pub signature: String,
    pub params: Vec<String>,
    pub returns_type: Option<String>,
    pub hash: String,
}

#[derive(Default)]
pub struct ContractExtractor;

impl ContractExtractor {
    pub fn extract_from_files(
        &self,
        root: &Path,
        files: &[PathBuf],
        phase: u32,
    ) -> Result<Vec<Contract>> {
        let mut contracts = Vec::new();
        for file in files {
            let content = match fs::read_to_string(file) {
                Ok(content) => content,
                Err(_) => continue,
            };
            let relative = file
                .strip_prefix(root)
                .unwrap_or(file)
                .to_string_lossy()
                .replace('\\', "/");
            contracts.extend(self.extract_from_content(&relative, &content, phase)?);
        }
        Ok(contracts)
    }

    pub fn extract_from_content(
        &self,
        file_path: &str,
        content: &str,
        phase: u32,
    ) -> Result<Vec<Contract>> {
        let mut contracts = Vec::new();
        contracts.extend(extract_with_regex(
            file_path,
            content,
            phase,
            "function",
            Regex::new(
                r"(?m)^\s*(?:pub\s+)?fn\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?:->\s*([^{;]+))?",
            )?,
        ));
        contracts.extend(extract_with_regex(
            file_path,
            content,
            phase,
            "function",
            Regex::new(r"(?m)^\s*(?:export\s+)?(?:async\s+)?function\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?::\s*([^{]+))?")?,
        ));
        contracts.extend(extract_with_regex(
            file_path,
            content,
            phase,
            "function",
            Regex::new(r"(?m)^\s*def\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?:->\s*([^:]+))?:")?,
        ));
        contracts.extend(extract_classes(file_path, content, phase)?);
        Ok(contracts)
    }
}

fn extract_with_regex(
    file_path: &str,
    content: &str,
    phase: u32,
    symbol_type: &str,
    regex: Regex,
) -> Vec<Contract> {
    regex
        .captures_iter(content)
        .map(|captures| {
            let name = captures.get(1).unwrap().as_str().to_string();
            let params = parse_params(captures.get(2).map(|m| m.as_str()).unwrap_or(""));
            let returns_type = captures.get(3).map(|m| m.as_str().trim().to_string());
            let signature = format!(
                "{}({}){}",
                name,
                params.join(", "),
                returns_type
                    .as_ref()
                    .map(|ret| format!(" -> {ret}"))
                    .unwrap_or_default()
            );
            Contract {
                symbol_name: name,
                symbol_type: symbol_type.to_string(),
                file_path: file_path.to_string(),
                phase_origin: phase,
                signature: signature.clone(),
                params,
                returns_type,
                hash: hex_hash(signature.as_bytes()),
            }
        })
        .collect()
}

fn extract_classes(file_path: &str, content: &str, phase: u32) -> Result<Vec<Contract>> {
    let regex = Regex::new(r"(?m)^\s*(?:export\s+)?(?:class|struct|enum)\s+([A-Za-z_]\w*)")?;
    Ok(regex
        .captures_iter(content)
        .map(|captures| {
            let name = captures.get(1).unwrap().as_str().to_string();
            Contract {
                symbol_name: name.clone(),
                symbol_type: "type".to_string(),
                file_path: file_path.to_string(),
                phase_origin: phase,
                signature: name.clone(),
                params: Vec::new(),
                returns_type: None,
                hash: hex_hash(name.as_bytes()),
            }
        })
        .collect())
}

fn parse_params(params: &str) -> Vec<String> {
    params
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            part.split(':')
                .next()
                .unwrap_or(part)
                .trim()
                .trim_start_matches('&')
                .trim_start_matches("mut ")
                .to_string()
        })
        .collect()
}

fn hex_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_rust_function_contract() {
        let contracts = ContractExtractor::default()
            .extract_from_content(
                "src/lib.rs",
                "pub fn greet(name: &str) -> String { String::new() }",
                1,
            )
            .unwrap();
        assert_eq!(contracts[0].symbol_name, "greet");
        assert_eq!(contracts[0].params, vec!["name"]);
    }
}
