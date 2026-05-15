//! AI integration module
//!
//! Provides the AI chat interface and command execution capabilities.
//! Supports multiple providers (OpenAI, Anthropic, local LLMs).

use serde::{Deserialize, Serialize};
use tracing;

/// AI chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

/// AI provider configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub provider_type: ProviderType,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub default_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProviderType {
    OpenAI,
    Anthropic,
    Ollama,
    OpenAICompatible,
}

/// AI command that can be executed in the terminal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AICommand {
    pub command: String,
    pub description: String,
    pub confirmed: bool,
}

/// AI plan with steps
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIPlan {
    pub title: String,
    pub steps: Vec<AICommand>,
    pub status: PlanStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlanStatus {
    Pending,
    Confirmed,
    Running,
    Completed,
    Failed,
}

/// Main AI client
pub struct AI {
    pub active_provider: String,
    pub providers: Vec<ProviderConfig>,
}

impl AI {
    pub fn new(config: &crate::config::Config) -> Self {
        AI {
            active_provider: config.providers.first()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "default".to_string()),
            providers: config
                .providers
                .iter()
                .map(|p| ProviderConfig {
                    name: p.name.clone(),
                    provider_type: match p.provider_type.as_str() {
                        "openai" => ProviderType::OpenAI,
                        "anthropic" => ProviderType::Anthropic,
                        "ollama" => ProviderType::Ollama,
                        _ => ProviderType::OpenAICompatible,
                    },
                    api_key: p.api_key.clone(),
                    base_url: p.base_url.clone(),
                    default_model: p.default.clone().unwrap_or_else(|| "default".to_string()),
                })
                .collect(),
        }
    }
}
