use reqwest;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::Mutex;
use futures::StreamExt;
use crate::config::LlmConfig;

#[derive(Clone)]
pub struct LlmClient {
    config: LlmConfig,
    http_client: reqwest::Client,
    providers: Arc<Mutex<Vec<ProviderImpl>>>,
}

#[derive(Debug, Clone)]
pub struct LlmMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct LlmResponse {
    pub content: String,
    pub model: String,
    pub finish_reason: String,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
    pub total_tokens: usize,
}

#[derive(Debug, Clone)]
pub enum ProviderType {
    OpenAI,
    Anthropic,
    Ollama,
    Custom(String),
}

#[derive(Debug, Clone)]
pub struct ProviderImpl {
    pub name: String,
    pub provider_type: ProviderType,
    pub api_key: String,
    pub base_url: String,
    pub models: Vec<String>,
}

impl Default for LlmClient {
    fn default() -> Self {
        Self::new(LlmConfig::default())
    }
}

impl LlmClient {
    pub fn new(config: LlmConfig) -> Self {
        Self {
            config,
            http_client: reqwest::Client::new(),
            providers: Arc::new(Mutex::new(vec![
                ProviderImpl {
                    name: "openai".to_string(),
                    provider_type: ProviderType::OpenAI,
                    api_key: String::new(),
                    base_url: "https://api.openai.com/v1".to_string(),
                    models: vec!["gpt-4".to_string(), "gpt-3.5-turbo".to_string()],
                },
            ])),
        }
    }

    pub async fn chat(
        &self,
        messages: &[LlmMessage],
        model: &str,
    ) -> Result<LlmResponse, String> {
        let provider = self.get_provider(&self.config.default_provider)
            .ok_or_else(|| format!("Provider not found: {}", self.config.default_provider))?;

        match provider.provider_type {
            ProviderType::OpenAI => self.chat_openai(messages, model).await,
            ProviderType::Anthropic => self.chat_anthropic(messages, model).await,
            ProviderType::Ollama => self.chat_ollama(messages, model).await,
            ProviderType::Custom(_) => self.chat_custom(messages, model).await,
        }
    }

    pub async fn chat_stream(
        &self,
        messages: &[LlmMessage],
        model: &str,
        on_chunk: Box<dyn Fn(&str) + Send + 'static>,
    ) -> Result<LlmResponse, String> {
        let provider = self.get_provider(&self.config.default_provider)
            .ok_or_else(|| format!("Provider not found: {}", self.config.default_provider))?;

        match provider.provider_type {
            ProviderType::OpenAI => {
                self.chat_openai_stream(messages, model, on_chunk).await
            }
            _ => {
                // Fallback: non-streaming
                self.chat(messages, model).await
            }
        }
    }

    async fn chat_openai(
        &self,
        messages: &[LlmMessage],
        model: &str,
    ) -> Result<LlmResponse, String> {
        let request = OpenAIChatRequest {
            model: model.to_string(),
            messages: messages.iter()
                .map(|m| OpenAIMessage {
                    role: m.role.clone(),
                    content: m.content.clone(),
                })
                .collect(),
            temperature: self.config.temperature,
            max_tokens: self.config.max_tokens,
            stream: false,
        };

        let response = self.http_client
            .post(format!("{}/chat/completions", self.get_api_key("openai")))
            .header("Authorization", format!("Bearer {}", self.get_api_key("openai")))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("OpenAI request failed: {}", e))?;

        let response_body: OpenAIChatResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse OpenAI response: {}", e))?;

        Ok(LlmResponse {
            content: response_body.choices[0].message.content.clone(),
            model: response_body.model,
            finish_reason: response_body.choices[0].finish_reason.clone(),
            usage: Some(Usage {
                prompt_tokens: response_body.usage.prompt_tokens,
                completion_tokens: response_body.usage.completion_tokens,
                total_tokens: response_body.usage.total_tokens,
            }),
        })
    }

    async fn chat_openai_stream(
        &self,
        messages: &[LlmMessage],
        model: &str,
        on_chunk: Box<dyn Fn(&str) + Send + 'static>,
    ) -> Result<LlmResponse, String> {
        let request = OpenAIChatRequest {
            model: model.to_string(),
            messages: messages.iter()
                .map(|m| OpenAIMessage {
                    role: m.role.clone(),
                    content: m.content.clone(),
                })
                .collect(),
            temperature: self.config.temperature,
            max_tokens: self.config.max_tokens,
            stream: true,
        };

        let response = self.http_client
            .post(format!("{}/chat/completions", self.get_api_key("openai")))
            .header("Authorization", format!("Bearer {}", self.get_api_key("openai")))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("OpenAI request failed: {}", e))?;

        let mut content = String::new();
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Stream chunk error: {}", e))?;
            let text = String::from_utf8_lossy(&chunk);
            for line in text.lines() {
                if line.starts_with("data: ") {
                    let data = &line[6..];
                    if data != "[DONE]" {
                        if let Ok(response_chunk) = serde_json::from_str::<OpenAIStreamChunk>(data) {
                            if let Some(delta) = &response_chunk.choices[0].delta.content {
                                content.push_str(delta);
                                on_chunk(delta);
                            }
                        }
                    }
                }
            }
        }

        Ok(LlmResponse {
            content,
            model: model.to_string(),
            finish_reason: "stop".to_string(),
            usage: None,
        })
    }

    async fn chat_anthropic(
        &self,
        _messages: &[LlmMessage],
        _model: &str,
    ) -> Result<LlmResponse, String> {
        // Anthropic-specific implementation
        unimplemented!("Anthropic chat not yet implemented")
    }

    async fn chat_ollama(
        &self,
        _messages: &[LlmMessage],
        _model: &str,
    ) -> Result<LlmResponse, String> {
        // Ollama-specific implementation
        unimplemented!("Ollama chat not yet implemented")
    }

    async fn chat_custom(
        &self,
        _messages: &[LlmMessage],
        _model: &str,
    ) -> Result<LlmResponse, String> {
        // Custom provider implementation
        unimplemented!("Custom provider chat not yet implemented")
    }

    fn get_api_key(&self, provider_name: &str) -> String {
        match provider_name {
            "openai" => std::env::var("OPENAI_API_KEY").unwrap_or_default(),
            "anthropic" => std::env::var("ANTHROPIC_API_KEY").unwrap_or_default(),
            _ => String::new(),
        }
    }

    fn get_provider(&self, name: &str) -> Option<ProviderImpl> {
        let providers = self.providers.lock();
        providers.iter().find(|p| p.name == name).cloned()
    }

    pub fn add_provider(&mut self, provider: ProviderImpl) {
        self.providers.lock().push(provider);
    }

    pub fn remove_provider(&mut self, name: &str) {
        self.providers.lock().retain(|p| p.name != name);
    }

    pub fn list_providers(&self) -> Vec<String> {
        let providers = self.providers.lock();
        providers.iter().map(|p| p.name.clone()).collect()
    }
}

// OpenAI types
#[derive(Debug, Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: f32,
    max_tokens: usize,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIChatResponse {
    choices: Vec<OpenAIChoice>,
    model: String,
    usage: OpenAIUsage,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
    finish_reason: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: usize,
    completion_tokens: usize,
    total_tokens: usize,
}

#[derive(Debug, Deserialize)]
struct OpenAIStreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: StreamDelta,
}

#[derive(Debug, Deserialize)]
struct StreamDelta {
    content: Option<String>,
}
