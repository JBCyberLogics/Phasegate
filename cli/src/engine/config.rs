use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseConfig {
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_philosophy")]
    pub philosophy: String,
    pub project: String,
    pub phase: u32,
    pub model: String,
    pub temperature: f32,
    pub max_retries: u32,
    pub phases: BTreeMap<u32, PhaseInfo>,
    #[serde(default)]
    pub auto_detect: AutoDetectConfig,
    #[serde(default)]
    pub ide_integration: IdeIntegrationConfig,
    #[serde(default)]
    pub llm_providers: LlmProvidersConfig,
    #[serde(default)]
    pub behavior: BehaviorConfig,
    #[serde(default)]
    pub phase_detection: PhaseDetectionConfig,
    #[serde(default)]
    pub contracts: ContractsConfig,
    #[serde(default)]
    pub patterns: PatternsConfig,
    #[serde(default)]
    pub startup: StartupConfig,
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(flatten)]
    pub extra: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseInfo {
    pub name: String,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoDetectConfig {
    pub enabled: bool,
    pub sources: Vec<String>,
    pub scan_ports: Vec<u16>,
    pub scan_env_vars: Vec<String>,
    pub scan_processes: Vec<String>,
    pub fallback_agent: String,
    pub fallback_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdeIntegrationConfig {
    pub vscode: VscodeIntegration,
    pub antigravity: AntigravityIntegration,
    pub cursor: CursorIntegration,
    pub terminal: TerminalIntegration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VscodeIntegration {
    pub api_endpoint: String,
    pub detect_active_model: bool,
    pub hook_on_save: bool,
    pub inline_diagnostics: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntigravityIntegration {
    pub api_endpoint: String,
    pub ai_panel_skill: bool,
    pub agent_hook: bool,
    pub fs_watcher: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorIntegration {
    pub settings_file: String,
    pub detect_active_model: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalIntegration {
    pub detect_ollama: bool,
    pub detect_opencode: bool,
    pub detect_lmstudio: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProvidersConfig {
    pub openai: ProviderConfig,
    pub anthropic: ProviderConfig,
    pub google: ProviderConfig,
    pub local: LocalProviderConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub models: Vec<String>,
    pub env_var: String,
    pub auto_select: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalProviderConfig {
    pub models: Vec<String>,
    pub endpoints: Vec<String>,
    pub auto_select: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorConfig {
    pub on_start: String,
    pub on_detect: String,
    pub on_error: String,
    pub on_lock: String,
    pub on_phase_change: String,
    pub background_by_default: bool,
    pub silent_by_default: bool,
    pub auto_lock_suggestion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseDetectionConfig {
    pub auto_detect: bool,
    pub infer_from_file_structure: bool,
    pub infer_from_git_branch: bool,
    pub default: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractsConfig {
    pub auto_extract: bool,
    pub auto_load: bool,
    pub source: String,
    pub fallback: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternsConfig {
    pub auto_load: bool,
    pub per_model_patterns: bool,
    pub source: String,
    pub learn_from_rejections: bool,
    pub share_anonymously: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupConfig {
    pub mode: String,
    pub checks: Vec<String>,
    pub timeout: u64,
    pub on_failure: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub status_bar: bool,
    pub inline_errors: bool,
    pub sidebar: bool,
    pub notifications: String,
    pub progress_indicator: String,
}

impl PhaseConfig {
    pub fn new(project: String, model: String, phases: BTreeMap<u32, PhaseInfo>) -> Self {
        Self {
            version: default_version(),
            philosophy: default_philosophy(),
            project,
            phase: 1,
            model,
            temperature: 0.3,
            max_retries: 3,
            phases,
            auto_detect: AutoDetectConfig::default(),
            ide_integration: IdeIntegrationConfig::default(),
            llm_providers: LlmProvidersConfig::default(),
            behavior: BehaviorConfig::default(),
            phase_detection: PhaseDetectionConfig::default(),
            contracts: ContractsConfig::default(),
            patterns: PatternsConfig::default(),
            startup: StartupConfig::default(),
            ui: UiConfig::default(),
            extra: HashMap::new(),
        }
    }

    pub fn read_from(path: &Path) -> Result<Self> {
        let content =
            fs::read_to_string(path).with_context(|| format!("read config {}", path.display()))?;
        serde_yaml::from_str(&content).with_context(|| format!("parse config {}", path.display()))
    }

    pub fn write_to(&self, path: &Path) -> Result<()> {
        fs::write(path, serde_yaml::to_string(self)?)
            .with_context(|| format!("write config {}", path.display()))
    }

    pub fn lock_phase(&mut self, phase: u32) {
        if let Some(info) = self.phases.get_mut(&phase) {
            info.locked = true;
        }
    }
}

impl Default for AutoDetectConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            sources: list(["vscode", "antigravity", "cursor", "windsurf", "terminal"]),
            scan_ports: vec![9876, 11434, 4891, 8080],
            scan_env_vars: list([
                "OPENAI_API_KEY",
                "ANTHROPIC_API_KEY",
                "GOOGLE_API_KEY",
                "CODEX_API_KEY",
            ]),
            scan_processes: list(["code", "antigravity", "cursor", "opencode", "ollama"]),
            fallback_agent: "claude".to_string(),
            fallback_model: "claude-3.5-sonnet".to_string(),
        }
    }
}

impl Default for IdeIntegrationConfig {
    fn default() -> Self {
        Self {
            vscode: VscodeIntegration {
                api_endpoint: "http://localhost:9876".to_string(),
                detect_active_model: true,
                hook_on_save: true,
                inline_diagnostics: true,
            },
            antigravity: AntigravityIntegration {
                api_endpoint: "http://localhost:9876".to_string(),
                ai_panel_skill: true,
                agent_hook: true,
                fs_watcher: true,
            },
            cursor: CursorIntegration {
                settings_file: "~/.cursor/settings.json".to_string(),
                detect_active_model: true,
            },
            terminal: TerminalIntegration {
                detect_ollama: true,
                detect_opencode: true,
                detect_lmstudio: true,
            },
        }
    }
}

impl Default for LlmProvidersConfig {
    fn default() -> Self {
        Self {
            openai: ProviderConfig {
                models: list(["codex", "gpt-4o", "gpt-4-turbo"]),
                env_var: "OPENAI_API_KEY".to_string(),
                auto_select: true,
            },
            anthropic: ProviderConfig {
                models: list(["claude-3.5-sonnet", "claude-3-opus"]),
                env_var: "ANTHROPIC_API_KEY".to_string(),
                auto_select: true,
            },
            google: ProviderConfig {
                models: list(["gemini-pro", "gemini-ultra"]),
                env_var: "GOOGLE_API_KEY".to_string(),
                auto_select: true,
            },
            local: LocalProviderConfig {
                models: list(["opencode", "llama", "mistral", "codellama"]),
                endpoints: list(["http://localhost:11434", "http://localhost:4891"]),
                auto_select: true,
            },
        }
    }
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            on_start: "auto".to_string(),
            on_detect: "silent".to_string(),
            on_error: "inline".to_string(),
            on_lock: "notification".to_string(),
            on_phase_change: "contextInject".to_string(),
            background_by_default: true,
            silent_by_default: true,
            auto_lock_suggestion: true,
        }
    }
}

impl Default for PhaseDetectionConfig {
    fn default() -> Self {
        Self {
            auto_detect: true,
            infer_from_file_structure: true,
            infer_from_git_branch: true,
            default: 1,
        }
    }
}

impl Default for ContractsConfig {
    fn default() -> Self {
        Self {
            auto_extract: true,
            auto_load: true,
            source: ".phasegate/contracts.json".to_string(),
            fallback: "builtin/patterns/default.json".to_string(),
        }
    }
}

impl Default for PatternsConfig {
    fn default() -> Self {
        Self {
            auto_load: true,
            per_model_patterns: true,
            source: ".phasegate/patterns.json".to_string(),
            learn_from_rejections: true,
            share_anonymously: false,
        }
    }
}

impl Default for StartupConfig {
    fn default() -> Self {
        Self {
            mode: "instant".to_string(),
            checks: list(["ide", "llm", "contracts", "files"]),
            timeout: 2000,
            on_failure: "continueSilently".to_string(),
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            status_bar: true,
            inline_errors: true,
            sidebar: false,
            notifications: "errorsOnly".to_string(),
            progress_indicator: "minimal".to_string(),
        }
    }
}

fn default_version() -> String {
    "1.0.0".to_string()
}

fn default_philosophy() -> String {
    "GSD - Get Stuff Done. Zero config. Auto-detect. Just works.".to_string()
}

fn list<const N: usize>(items: [&str; N]) -> Vec<String> {
    items.into_iter().map(str::to_string).collect()
}
