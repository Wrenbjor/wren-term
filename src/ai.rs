//! AI integration module.
//!
//! Provides the AI chat interface and command execution capabilities.
//! Supports multiple providers (OpenAI, Anthropic, Ollama, custom).

use eyre;
use serde::{Deserialize, Serialize};
use tracing;

/// AI chat message (for API)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
}

/// Message role (for API)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    #[serde(rename = "system")]
    System,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "tool")]
    Tool,
}

/// AI plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIPlan {
    pub title: String,
    pub steps: Vec<AICommand>,
    pub status: PlanStatus,
}

/// AI command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AICommand {
    pub command: String,
    pub description: String,
    pub confirmed: bool,
}

/// Plan status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlanStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "approved")]
    Approved,
    #[serde(rename = "rejected")]
    Rejected,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "done")]
    Done,
}

impl Default for PlanStatus {
    fn default() -> Self { PlanStatus::Pending }
}

/// AI provider configuration
#[derive(Debug, Clone, Default)]
pub struct ProviderConfig {
    pub name: String,
    pub provider_type: ProviderType,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub default_model: String,
}

/// Provider type
#[derive(Debug, Clone, PartialEq, Default)]
pub enum ProviderType {
    OpenAI,
    #[default]
    Anthropic,
    Ollama,
    OpenAICompatible,
}

impl Serialize for ProviderType {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let s = match self {
            ProviderType::OpenAI => "openai",
            ProviderType::Anthropic => "anthropic",
            ProviderType::Ollama => "ollama",
            ProviderType::OpenAICompatible => "openai_compatible",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for ProviderType {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "openai" => Ok(ProviderType::OpenAI),
            "anthropic" => Ok(ProviderType::Anthropic),
            "ollama" => Ok(ProviderType::Ollama),
            "openai_compatible" => Ok(ProviderType::OpenAICompatible),
            _ => Ok(ProviderType::default()),
        }
    }
}

/// LLM client for making API calls
pub struct LlmClient {
    client: reqwest::blocking::Client,
    provider: ProviderConfig,
}

impl LlmClient {
    pub fn new(provider: ProviderConfig) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .expect("Failed to create HTTP client");
        LlmClient { client, provider }
    }

    pub fn chat(&self, messages: &[Message]) -> eyre::Result<String> {
        let body = self.build_request_body(messages, false);
        let url = self.get_chat_url();
        tracing::info!("LLM call to {} (model: {})", url, self.provider.default_model);

        let request = self.client.post(&url).json(&body);
        let request = self.add_auth_header(request);
        let response = request.send()?;
        let text = response.text()?;

        if text.contains("error") {
            tracing::error!("LLM API error: {}", text);
            return Err(eyre::eyre!("LLM API error: {}", text));
        }

        let parsed: LlmResponse = serde_json::from_str(&text)?;
        Ok(parsed.choices[0].message.content.clone())
    }

    pub fn chat_stream(
        &self,
        messages: &[Message],
        on_token: impl Fn(&str),
    ) -> eyre::Result<()> {
        let body = self.build_request_body(messages, true);
        let url = self.get_chat_url();
        tracing::info!(
            "LLM streaming call to {} (model: {})",
            url,
            self.provider.default_model
        );

        let request = self.client.post(&url).json(&body);
        let request = self.add_auth_header(request);
        let response = request.send()?;

        let text = response.text()?;
        for line in text.lines() {
            if line.starts_with("data: ") {
                let data = &line[6..];
                if data == "[DONE]" {
                    return Ok(());
                }
                if let Ok(parsed) = serde_json::from_str::<LlmStreamChunk>(data) {
                    if let Some(content) = parsed.delta.content {
                        on_token(&content);
                    }
                }
            }
        }
        Ok(())
    }

    fn build_request_body(&self, messages: &[Message], stream: bool) -> serde_json::Value {
        if self.provider.provider_type == ProviderType::Anthropic {
            let anthropic_messages: Vec<serde_json::Value> = messages
                .iter()
                .filter(|m| {
                    m.role == MessageRole::User || m.role == MessageRole::Assistant
                })
                .map(|m| {
                    serde_json::json!({
                        "role": match m.role {
                            MessageRole::User => "user",
                            _ => "assistant",
                        },
                        "content": m.content,
                    })
                })
                .collect();

            serde_json::json!({
                "model": self.provider.default_model,
                "messages": anthropic_messages,
                "max_tokens": 4096,
                "stream": stream,
            })
        } else {
            serde_json::json!({
                "model": self.provider.default_model,
                "messages": messages.iter().map(|m| {
                    serde_json::json!({
                        "role": match m.role {
                            MessageRole::System => "system",
                            MessageRole::User => "user",
                            MessageRole::Assistant => "assistant",
                            MessageRole::Tool => "tool",
                        },
                        "content": m.content,
                    })
                }).collect::<Vec<_>>(),
                "stream": stream,
            })
        }
    }

    fn get_chat_url(&self) -> String {
        match self.provider.provider_type {
            ProviderType::Anthropic => {
                let base = self.provider.base_url.as_deref()
                    .unwrap_or("https://api.anthropic.com");
                format!("{}/v1/messages", base)
            }
            _ => {
                let base = self.provider.base_url.as_deref()
                    .unwrap_or("https://api.openai.com");
                format!("{}/v1/chat/completions", base)
            }
        }
    }

    fn add_auth_header(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        match self.provider.provider_type {
            ProviderType::Anthropic => {
                let key = self.provider.api_key.as_deref().unwrap_or("");
                request
                    .header("x-api-key", key)
                    .header("anthropic-version", "2023-06-01")
            }
            ProviderType::OpenAI
            | ProviderType::Ollama
            | ProviderType::OpenAICompatible => {
                let key = self.provider.api_key.as_deref().unwrap_or("");
                request.header("Authorization", format!("Bearer {}", key))
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct LlmResponse {
    choices: Vec<LlmChoice>,
}

#[derive(Debug, Deserialize)]
struct LlmChoice {
    message: LlmMessage,
}

#[derive(Debug, Deserialize)]
struct LlmMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct LlmStreamChunk {
    delta: LlmDelta,
}

#[derive(Debug, Deserialize)]
struct LlmDelta {
    content: Option<String>,
}

/// AI module wrapper
#[derive(Clone)]
pub struct AI {
    pub providers: Vec<ProviderConfig>,
}

impl AI {
    pub fn new(provider: ProviderConfig) -> Self {
        AI {
            providers: vec![provider],
        }
    }

    pub fn get_default_provider(&self) -> ProviderConfig {
        self.providers.first().cloned().unwrap_or_default()
    }
}

impl Default for AI {
    fn default() -> Self {
        AI {
            providers: vec![ProviderConfig::default()],
        }
    }
}
