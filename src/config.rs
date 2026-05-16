//! Configuration management for Wren_Term.
//!
//! Loads and manages application configuration from YAML files.
//! Supports provider configuration for AI services.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use tracing;

/// AI provider configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderConfig {
    pub name: String,
    pub provider_type: String,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub default: Option<String>,
}

/// Terminal configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TerminalConfig {
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default = "default_terminal_shell")]
    pub terminal_shell: String,
    #[serde(default = "default_theme")]
    pub theme: String,
}

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub providers: Vec<ProviderConfig>,
    pub terminal: TerminalConfig,
    pub window_width: u32,
    pub window_height: u32,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u32,
    #[serde(default)]
    pub config_path: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            providers: vec![ProviderConfig {
                name: "Ollama".to_string(),
                provider_type: "Ollama".to_string(),
                api_key: Some("ollama".to_string()),
                base_url: Some("http://localhost:8001/v1".to_string()),
                default: Some("qwen3.6-35b-claude47-opus".to_string()),
            }],
            terminal: TerminalConfig::default(),
            window_width: default_window_width(),
            window_height: default_window_height(),
            sidebar_width: default_sidebar_width(),
            config_path: default_config_path(),
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Config::default()
    }

    pub fn load() -> Result<Self, color_eyre::Report> {
        let path = default_config_path();
        match fs::read_to_string(&path) {
            Ok(contents) => {
                let config: Config = serde_yaml::from_str(&contents)?;
                tracing::info!("Loaded config from {}", path);
                Ok(config)
            }
            Err(e) => {
                tracing::info!("No config file found, using defaults: {}", e);
                let config = Config::default();
                config.save()?;
                Ok(config)
            }
        }
    }

    /// Save config to disk.
    pub fn save(&self) -> Result<(), color_eyre::Report> {
        let yaml = serde_yaml::to_string(self)?;
        let path = &self.config_path;
        fs::create_dir_all(path.rsplit_once('/').map(|p| p.0).unwrap_or("."))?;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;
        file.write_all(yaml.as_bytes())?;
        tracing::info!("Config saved to {}", path);
        Ok(())
    }
}

pub fn load_config() -> Result<Config, color_eyre::Report> {
    Config::load()
}

fn default_window_width() -> u32 { 1200 }
fn default_window_height() -> u32 { 800 }
fn default_sidebar_width() -> u32 { 400 }
fn default_font_size() -> f32 { 14.0 }
fn default_font_family() -> String { "JetBrains Mono".to_string() }
fn default_terminal_shell() -> String { "/usr/bin/bash".to_string() }
fn default_theme() -> String { "dark".to_string() }
fn default_config_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/user".to_string());
    format!("{}/.wren_term/config.yaml", home)
}
