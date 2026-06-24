use serde::Serialize;

#[allow(dead_code)]
#[derive(Debug, Serialize)]
pub struct ContextReminder {
    pub phase: u32,
    pub locked_contracts: i64,
    pub reminder: String,
}

impl ContextReminder {
    #[allow(dead_code)]
    pub fn new(phase: u32, locked_contracts: i64) -> Self {
        Self {
            phase,
            locked_contracts,
            reminder: format!(
                "PhaseGate active: you are in phase {phase}. Do not edit locked files or invent symbols outside the contract registry."
            ),
        }
    }
}
