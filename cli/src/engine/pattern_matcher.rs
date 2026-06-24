use anyhow::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternSet {
    pub forbidden: Vec<ForbiddenPattern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForbiddenPattern {
    pub pattern: String,
    pub message: String,
    pub severity: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PatternMatch {
    pub line: usize,
    pub severity: String,
    pub message: String,
    pub matched: String,
}

impl Default for PatternSet {
    fn default() -> Self {
        Self {
            forbidden: vec![
                ForbiddenPattern {
                    pattern: r"execute\(.*SELECT".to_string(),
                    message: "Use repository pattern instead of raw SQL".to_string(),
                    severity: "error".to_string(),
                },
                ForbiddenPattern {
                    pattern: r"import.*from.*future".to_string(),
                    message: "No forward references to files not yet created".to_string(),
                    severity: "error".to_string(),
                },
                ForbiddenPattern {
                    pattern: r"TODO|FIXME|HACK".to_string(),
                    message: "No placeholder markers in locked phases".to_string(),
                    severity: "warning".to_string(),
                },
            ],
        }
    }
}

impl PatternSet {
    pub fn read_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
    }
}

pub struct PatternMatcher {
    compiled: Vec<(Regex, ForbiddenPattern)>,
}

impl PatternMatcher {
    pub fn new(patterns: PatternSet) -> Result<Self> {
        let compiled = patterns
            .forbidden
            .into_iter()
            .map(|pattern| Regex::new(&pattern.pattern).map(|regex| (regex, pattern)))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self { compiled })
    }

    pub fn check(&self, content: &str) -> Vec<PatternMatch> {
        let mut matches = Vec::new();
        for (index, line) in content.lines().enumerate() {
            for (regex, pattern) in &self.compiled {
                if let Some(found) = regex.find(line) {
                    matches.push(PatternMatch {
                        line: index + 1,
                        severity: pattern.severity.clone(),
                        message: pattern.message.clone(),
                        matched: found.as_str().to_string(),
                    });
                }
            }
        }
        matches
    }
}
