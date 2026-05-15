//! Configuration management for Wren_Term
//!
//! Loads and manages application configuration from YAML files.
//! Supports provider configuration for AI services.

use std::path::PathBuf;
use std::fs;
use color_eyre::Result;
use serde::{Deserialize, Serialize};
use tracing;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub providers: Vec<Provider>,
    pub terminal: TerminalConfig,
    pub ui: UIConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub name: String,
    pub provider_type: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub models: Vec<Model>,
    pub default: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub name: String,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub font_size: f32,
    pub theme: String,
    pub scrollback_lines: usize,
    pub cursor_style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIConfig {
    pub sidebar_width: f32,
    pub theme: String,
    pub font_family: String,
    pub font_size: f32,
}

impl Config {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
            terminal: TerminalConfig {
                font_size: 14.0,
                theme: "default".to_string(),
                scrollback_lines: 10000,
                cursor_style: "block".to_string(),
            },
            ui: UIConfig {
                sidebar_width: 400.0,
                theme: "default".to_string(),
                font_family: "JetBrains Mono".to_string(),
                font_size: 14.0,
            },
        }
    }
}

pub fn load_config() -> Result<Config> {
    let config_path = default_config_path();
    tracing::info!("Loading config from: {:?}", config_path);
    
    if config_path.exists() {
        let content = fs::read_to_string(&config_path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        tracing::info!("Config loaded successfully with {} providers", config.providers.len());
        Ok(config)
    } else {
        let config = Config::new();
        tracing::warn!("No config file found, using defaults");
        Ok(config)
    }
}

pub fn default_config_path() -> PathBuf {
    let home = dirs::home_dir().expect("Home directory not found");
    home.join(".config").join("wren_term").join("config.yaml")
}
