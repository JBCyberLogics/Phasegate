use crate::engine::project::Project;
use anyhow::{bail, Result};
use clap::{Args, Subcommand};

#[derive(Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub command: ConfigCommand,
}

#[derive(Subcommand)]
pub enum ConfigCommand {
    Set { key: String, value: String },
    Get { key: String },
    List,
    Unset { key: String },
}

pub fn run(args: ConfigArgs) -> Result<()> {
    let mut project = Project::discover_current()?;
    match args.command {
        ConfigCommand::Set { key, value } => {
            set_value(&mut project.config, &key, Some(value))?;
            project.save_config()?;
        }
        ConfigCommand::Get { key } => {
            if let Some(value) = get_value(&project.config, &key) {
                println!("{value}");
            } else {
                bail!("unknown config key: {key}");
            }
        }
        ConfigCommand::List => {
            println!("{}", serde_yaml::to_string(&project.config)?);
        }
        ConfigCommand::Unset { key } => {
            set_value(&mut project.config, &key, None)?;
            project.save_config()?;
        }
    }
    Ok(())
}

fn get_value(config: &crate::engine::config::PhaseConfig, key: &str) -> Option<String> {
    match key {
        "project" => Some(config.project.clone()),
        "phase" => Some(config.phase.to_string()),
        "llm.model" | "model" => Some(config.model.clone()),
        "llm.temperature" | "temperature" => Some(config.temperature.to_string()),
        "max_retries" => Some(config.max_retries.to_string()),
        "auto_detect.enabled" => Some(config.auto_detect.enabled.to_string()),
        "auto_detect.fallback_agent" => Some(config.auto_detect.fallback_agent.clone()),
        "auto_detect.fallback_model" => Some(config.auto_detect.fallback_model.clone()),
        "behavior.background_by_default" => Some(config.behavior.background_by_default.to_string()),
        "behavior.silent_by_default" => Some(config.behavior.silent_by_default.to_string()),
        "behavior.auto_lock_suggestion" => Some(config.behavior.auto_lock_suggestion.to_string()),
        "startup.timeout" => Some(config.startup.timeout.to_string()),
        "ui.sidebar" => Some(config.ui.sidebar.to_string()),
        "ui.notifications" => Some(config.ui.notifications.clone()),
        _ => config.extra.get(key).cloned(),
    }
}

fn set_value(
    config: &mut crate::engine::config::PhaseConfig,
    key: &str,
    value: Option<String>,
) -> Result<()> {
    match (key, value) {
        ("project", Some(value)) => config.project = value,
        ("phase", Some(value)) => config.phase = value.parse()?,
        ("llm.model" | "model", Some(value)) => config.model = value,
        ("llm.temperature" | "temperature", Some(value)) => config.temperature = value.parse()?,
        ("max_retries", Some(value)) => config.max_retries = value.parse()?,
        ("auto_detect.enabled", Some(value)) => config.auto_detect.enabled = value.parse()?,
        ("auto_detect.fallback_agent", Some(value)) => config.auto_detect.fallback_agent = value,
        ("auto_detect.fallback_model", Some(value)) => config.auto_detect.fallback_model = value,
        ("behavior.background_by_default", Some(value)) => {
            config.behavior.background_by_default = value.parse()?
        }
        ("behavior.silent_by_default", Some(value)) => {
            config.behavior.silent_by_default = value.parse()?
        }
        ("behavior.auto_lock_suggestion", Some(value)) => {
            config.behavior.auto_lock_suggestion = value.parse()?
        }
        ("startup.timeout", Some(value)) => config.startup.timeout = value.parse()?,
        ("ui.sidebar", Some(value)) => config.ui.sidebar = value.parse()?,
        ("ui.notifications", Some(value)) => config.ui.notifications = value,
        (
            "project"
            | "phase"
            | "llm.model"
            | "model"
            | "llm.temperature"
            | "temperature"
            | "max_retries"
            | "auto_detect.enabled"
            | "auto_detect.fallback_agent"
            | "auto_detect.fallback_model"
            | "behavior.background_by_default"
            | "behavior.silent_by_default"
            | "behavior.auto_lock_suggestion"
            | "startup.timeout"
            | "ui.sidebar"
            | "ui.notifications",
            None,
        ) => {
            bail!("built-in key {key} cannot be unset")
        }
        (other, Some(value)) => {
            config.extra.insert(other.to_string(), value);
        }
        (other, None) => {
            config.extra.remove(other);
        }
    }
    Ok(())
}
