use once_cell::sync::Lazy;
use std::time::Duration;

/// OpenAI configuration loaded from environment variables
#[derive(Debug, Clone)]
pub struct OpenAIConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub timeout: Duration,
    pub max_retries: u32,
    pub reasoning_effort: Option<String>,
    pub temperature_narratives: f32,
    pub temperature_stances: f32,
    pub temperature_manifesto: f32,
    pub temperature_summary: f32,
}

impl OpenAIConfig {
    pub fn from_env() -> Self {
        Self {
            api_key: std::env::var("OPENAI_API_KEY").unwrap_or_default(),
            base_url: std::env::var("OPENAI_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".into()),
            model: std::env::var("OPENAI_MODEL")
                .unwrap_or_else(|_| "gpt-4o".into()),
            timeout: Duration::from_secs(
                std::env::var("OPENAI_TIMEOUT_SECS")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(30),
            ),
            max_retries: std::env::var("OPENAI_MAX_RETRIES")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(3),
            reasoning_effort: std::env::var("OPENAI_REASONING_EFFORT").ok(),
            temperature_narratives: std::env::var("OPENAI_TEMPERATURE_NARRATIVES")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.7),
            temperature_stances: std::env::var("OPENAI_TEMPERATURE_STANCES")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.4),
            temperature_manifesto: std::env::var("OPENAI_TEMPERATURE_MANIFESTO")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.5),
            temperature_summary: std::env::var("OPENAI_TEMPERATURE_SUMMARY")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.3),
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
    }
}

pub static OPENAI_CONFIG: Lazy<OpenAIConfig> = Lazy::new(OpenAIConfig::from_env);

/// Check if LLM health endpoint is enabled
pub fn llm_health_enabled() -> bool {
    std::env::var("LLM_HEALTH_ENABLED")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false)
}
