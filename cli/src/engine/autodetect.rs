use crate::engine::config::PhaseConfig;
use serde::Serialize;
use std::collections::BTreeSet;
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct DetectionReport {
    pub enabled: bool,
    pub selected_agent: String,
    pub selected_model: String,
    pub detected_ide: Option<String>,
    pub detected_provider: Option<String>,
    pub detected_endpoint: Option<String>,
    pub credentials: Vec<String>,
    pub processes: Vec<String>,
    pub open_ports: Vec<u16>,
    pub active_model_hint: Option<String>,
}

pub fn detect(config: &PhaseConfig) -> DetectionReport {
    if !config.auto_detect.enabled {
        return DetectionReport {
            enabled: false,
            selected_agent: config.auto_detect.fallback_agent.clone(),
            selected_model: config.model.clone(),
            detected_ide: None,
            detected_provider: None,
            detected_endpoint: None,
            credentials: Vec::new(),
            processes: Vec::new(),
            open_ports: Vec::new(),
            active_model_hint: None,
        };
    }

    let running_processes = running_processes();
    let matched_processes = match_processes(&config.auto_detect.scan_processes, &running_processes);
    let open_ports = open_ports(&config.auto_detect.scan_ports, config.startup.timeout);
    let credentials = present_env_vars(&config.auto_detect.scan_env_vars);
    let active_model_hint = cursor_model_hint(&config.ide_integration.cursor.settings_file);
    let detected_ide = detect_ide(&matched_processes);
    let (detected_provider, detected_endpoint, selected_model) = select_provider(
        config,
        &credentials,
        &open_ports,
        active_model_hint.as_deref(),
    );

    DetectionReport {
        enabled: true,
        selected_agent: detected_ide
            .clone()
            .unwrap_or_else(|| config.auto_detect.fallback_agent.clone()),
        selected_model,
        detected_ide,
        detected_provider,
        detected_endpoint,
        credentials,
        processes: matched_processes,
        open_ports,
        active_model_hint,
    }
}

fn present_env_vars(names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|name| std::env::var_os(name.as_str()).is_some())
        .cloned()
        .collect()
}

fn running_processes() -> Vec<String> {
    #[cfg(target_os = "windows")]
    let output = Command::new("tasklist").output();
    #[cfg(not(target_os = "windows"))]
    let output = Command::new("ps").args(["-eo", "comm="]).output();

    output
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).to_string())
        .unwrap_or_default()
        .lines()
        .map(|line| {
            line.trim()
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(line)
                .trim_end_matches(".exe")
                .to_ascii_lowercase()
        })
        .filter(|line| !line.is_empty())
        .collect()
}

fn match_processes(wanted: &[String], running: &[String]) -> Vec<String> {
    let wanted = wanted
        .iter()
        .map(|item| item.to_ascii_lowercase())
        .collect::<Vec<_>>();
    running
        .iter()
        .filter(|process| {
            wanted
                .iter()
                .any(|wanted| process == &wanted || process.contains(wanted))
        })
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn open_ports(ports: &[u16], startup_timeout_ms: u64) -> Vec<u16> {
    let timeout = Duration::from_millis(startup_timeout_ms.clamp(50, 500));
    ports
        .iter()
        .copied()
        .filter(|port| {
            let addr = SocketAddr::from(([127, 0, 0, 1], *port));
            TcpStream::connect_timeout(&addr, timeout).is_ok()
        })
        .collect()
}

fn detect_ide(processes: &[String]) -> Option<String> {
    let ordered = [
        ("antigravity", "antigravity"),
        ("cursor", "cursor"),
        ("windsurf", "windsurf"),
        ("code", "vscode"),
        ("opencode", "opencode"),
    ];
    ordered
        .iter()
        .find(|(needle, _)| processes.iter().any(|process| process.contains(needle)))
        .map(|(_, name)| (*name).to_string())
}

fn select_provider(
    config: &PhaseConfig,
    credentials: &[String],
    open_ports: &[u16],
    active_model_hint: Option<&str>,
) -> (Option<String>, Option<String>, String) {
    if let Some(model) = active_model_hint {
        if let Some(provider) = provider_for_model(config, model) {
            return (Some(provider), None, model.to_string());
        }
    }

    let providers = [
        (
            "openai",
            &config.llm_providers.openai.env_var,
            &config.llm_providers.openai.models,
            config.llm_providers.openai.auto_select,
        ),
        (
            "anthropic",
            &config.llm_providers.anthropic.env_var,
            &config.llm_providers.anthropic.models,
            config.llm_providers.anthropic.auto_select,
        ),
        (
            "google",
            &config.llm_providers.google.env_var,
            &config.llm_providers.google.models,
            config.llm_providers.google.auto_select,
        ),
    ];

    for (provider, env_var, models, auto_select) in providers {
        if auto_select && credentials.iter().any(|name| name == env_var) {
            return (
                Some(provider.to_string()),
                None,
                models
                    .first()
                    .cloned()
                    .unwrap_or_else(|| config.auto_detect.fallback_model.clone()),
            );
        }
    }

    if credentials.iter().any(|name| name == "CODEX_API_KEY") {
        return (Some("openai".to_string()), None, "codex".to_string());
    }

    if config.llm_providers.local.auto_select {
        for endpoint in &config.llm_providers.local.endpoints {
            if let Some(port) = endpoint_port(endpoint) {
                if open_ports.contains(&port) {
                    return (
                        Some("local".to_string()),
                        Some(endpoint.clone()),
                        config
                            .llm_providers
                            .local
                            .models
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "llama".to_string()),
                    );
                }
            }
        }
    }

    (
        Some(config.auto_detect.fallback_agent.clone()),
        None,
        config.auto_detect.fallback_model.clone(),
    )
}

fn provider_for_model(config: &PhaseConfig, model: &str) -> Option<String> {
    let contains = |models: &[String]| models.iter().any(|candidate| candidate == model);
    if contains(&config.llm_providers.openai.models) {
        Some("openai".to_string())
    } else if contains(&config.llm_providers.anthropic.models) {
        Some("anthropic".to_string())
    } else if contains(&config.llm_providers.google.models) {
        Some("google".to_string())
    } else if contains(&config.llm_providers.local.models) {
        Some("local".to_string())
    } else {
        None
    }
}

fn endpoint_port(endpoint: &str) -> Option<u16> {
    endpoint
        .rsplit_once(':')
        .and_then(|(_, port)| port.trim_end_matches('/').parse().ok())
}

fn cursor_model_hint(settings_file: &str) -> Option<String> {
    let path = expand_home(settings_file)?;
    let content = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&content).ok()?;
    find_model_string(&value)
}

fn find_model_string(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map {
                let key = key.to_ascii_lowercase();
                if key.contains("model") {
                    if let Some(model) = value.as_str() {
                        return Some(model.to_string());
                    }
                }
                if let Some(model) = find_model_string(value) {
                    return Some(model);
                }
            }
            None
        }
        serde_json::Value::Array(items) => items.iter().find_map(find_model_string),
        _ => None,
    }
}

fn expand_home(path: &str) -> Option<PathBuf> {
    if let Some(rest) = path.strip_prefix("~/") {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|home| PathBuf::from(home).join(rest))
    } else {
        Some(PathBuf::from(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::init::{run as init, InitArgs};
    use crate::engine::project::Project;
    use tempfile::tempdir;

    #[test]
    fn falls_back_when_nothing_detected() {
        let dir = tempdir().unwrap();
        init(InitArgs {
            project_path: Some(dir.path().to_path_buf()),
            force: false,
            model: None,
        })
        .unwrap();
        let project = Project::discover_from(dir.path()).unwrap();
        let report = detect(&project.config);
        assert!(report.enabled);
        assert!(!report.selected_model.is_empty());
    }

    #[test]
    fn parses_endpoint_port() {
        assert_eq!(endpoint_port("http://localhost:11434"), Some(11434));
        assert_eq!(endpoint_port("http://localhost:11434/"), Some(11434));
    }
}
