use serde::Serialize;

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
pub struct HallucinationEntry {
    pub symbol_name: String,
    pub phase: u32,
    pub model: String,
    pub error_type: String,
    pub message: String,
    pub suggestion: Option<String>,
}
