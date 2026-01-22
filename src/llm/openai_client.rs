use rand::Rng;
use reqwest::Client;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::time::Duration;

use crate::config::OPENAI_CONFIG;
use super::types::LLMError;

/// OpenAI client with retry logic and structured outputs
#[derive(Clone)]
pub struct OpenAIClient {
    client: Client,
}

impl OpenAIClient {
    pub fn new() -> Result<Self, LLMError> {
        let client = Client::builder()
            .timeout(OPENAI_CONFIG.timeout)
            .build()
            .map_err(|e| LLMError::Network(e.to_string()))?;

        Ok(Self { client })
    }

    /// Generate a structured response from OpenAI
    pub async fn generate_structured<T: DeserializeOwned>(
        &self,
        messages: Vec<Value>,
        schema: Value,
        temperature: f32,
        request_id: Option<&str>,
    ) -> Result<T, LLMError> {
        if !OPENAI_CONFIG.is_configured() {
            return Err(LLMError::NotConfigured);
        }

        let mut last_error: Option<LLMError> = None;
        let backoff_ms = [250, 750, 1500];

        for attempt in 0..=OPENAI_CONFIG.max_retries {
            if attempt > 0 {
                let base_delay = backoff_ms.get(attempt as usize - 1).copied().unwrap_or(1500);
                let jitter = rand::thread_rng().gen_range(0..=100);
                let delay = Duration::from_millis(base_delay + jitter);
                
                tracing::warn!(
                    attempt = attempt,
                    delay_ms = delay.as_millis(),
                    request_id = request_id,
                    "Retrying OpenAI request"
                );
                
                tokio::time::sleep(delay).await;
            }

            match self.make_request::<T>(&messages, &schema, temperature, request_id).await {
                Ok(response) => return Ok(response),
                Err(e) => {
                    if e.is_retryable() && attempt < OPENAI_CONFIG.max_retries {
                        tracing::warn!(
                            error = %e,
                            attempt = attempt,
                            request_id = request_id,
                            "Retryable error occurred"
                        );
                        last_error = Some(e);
                        continue;
                    }
                    return Err(e);
                }
            }
        }

        Err(last_error.unwrap_or(LLMError::RequestFailed("Max retries exceeded".into())))
    }

    async fn make_request<T: DeserializeOwned>(
        &self,
        messages: &[Value],
        schema: &Value,
        temperature: f32,
        request_id: Option<&str>,
    ) -> Result<T, LLMError> {
        let url = format!("{}/chat/completions", OPENAI_CONFIG.base_url);

        let mut body = json!({
            "model": OPENAI_CONFIG.model,
            "messages": messages,
            "temperature": temperature,
            "response_format": {
                "type": "json_schema",
                "json_schema": schema
            }
        });

        // Add reasoning effort if configured and model supports it
        if let Some(ref effort) = OPENAI_CONFIG.reasoning_effort {
            body["reasoning_effort"] = json!(effort);
        }

        tracing::debug!(
            model = %OPENAI_CONFIG.model,
            temperature = temperature,
            request_id = request_id,
            "Sending request to OpenAI"
        );

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", OPENAI_CONFIG.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    LLMError::Timeout(OPENAI_CONFIG.timeout.as_secs())
                } else if e.is_connect() {
                    LLMError::Network(format!("Connection failed: {}", e))
                } else {
                    LLMError::Network(e.to_string())
                }
            })?;

        let status = response.status();
        
        if status == 429 {
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse().ok());
            return Err(LLMError::RateLimited { retry_after_secs: retry_after });
        }

        if status == 408 {
            return Err(LLMError::Timeout(OPENAI_CONFIG.timeout.as_secs()));
        }

        if status.is_server_error() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LLMError::ServerError {
                status: status.as_u16(),
                message: error_text,
            });
        }

        if status.is_client_error() {
            let error_body: Value = response.json().await.unwrap_or_default();
            let error_msg = error_body["error"]["message"]
                .as_str()
                .unwrap_or("Unknown error")
                .to_string();
            
            // Check for content filter
            if error_msg.contains("content_filter") || error_msg.contains("content_policy") {
                return Err(LLMError::ContentFiltered(error_msg));
            }
            
            return Err(LLMError::BadRequest(error_msg));
        }

        let response_body: Value = response
            .json()
            .await
            .map_err(|e| LLMError::InvalidResponse(format!("Failed to parse response: {}", e)))?;

        // Extract content from OpenAI response
        let content = response_body["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| LLMError::InvalidResponse("No content in response".into()))?;

        tracing::debug!(
            request_id = request_id,
            content_length = content.len(),
            "Received response from OpenAI"
        );

        // Parse the structured output
        serde_json::from_str(content).map_err(|e| {
            tracing::error!(
                error = %e,
                content = content,
                request_id = request_id,
                "Failed to deserialize structured output"
            );
            LLMError::InvalidResponse(format!("Failed to deserialize: {}", e))
        })
    }
}

impl Default for OpenAIClient {
    fn default() -> Self {
        Self::new().expect("Failed to create OpenAI client")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_error_retryable() {
        assert!(LLMError::RateLimited { retry_after_secs: None }.is_retryable());
        assert!(LLMError::Timeout(30).is_retryable());
        assert!(LLMError::Network("test".into()).is_retryable());
        assert!(LLMError::ServerError { status: 500, message: "test".into() }.is_retryable());
        
        assert!(!LLMError::BadRequest("test".into()).is_retryable());
        assert!(!LLMError::NotConfigured.is_retryable());
        assert!(!LLMError::ContentFiltered("test".into()).is_retryable());
    }
}
