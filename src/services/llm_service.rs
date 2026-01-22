use uuid::Uuid;

use crate::config::OPENAI_CONFIG;
use crate::llm::{
    openai_client::OpenAIClient,
    prompts::{self, ManifestoInput, SummaryInput},
    schemas,
    types::{
        HealthCheckResponse, LLMError, ManifestoResponse, NarrativesResponse, StancesResponse,
        SummaryResponse,
    },
};

/// High-level LLM service for Through
pub struct LLMService {
    client: OpenAIClient,
}

impl LLMService {
    pub fn new() -> Result<Self, LLMError> {
        Ok(Self {
            client: OpenAIClient::new()?,
        })
    }

    /// Check if the LLM service is configured
    pub fn is_configured(&self) -> bool {
        OPENAI_CONFIG.is_configured()
    }

    /// Generate narrative options for a lens input
    pub async fn generate_narratives(
        &self,
        lens_text: &str,
        user_id: Option<Uuid>,
    ) -> Result<NarrativesResponse, LLMError> {
        let request_id = Uuid::new_v4().to_string();
        
        tracing::info!(
            request_id = %request_id,
            user_id = ?user_id,
            lens_length = lens_text.len(),
            "Generating narratives"
        );

        let messages = prompts::narratives_prompt(lens_text);
        let schema = schemas::narratives_schema();

        let result: NarrativesResponse = self
            .client
            .generate_structured(
                messages,
                schema,
                OPENAI_CONFIG.temperature_narratives,
                Some(&request_id),
            )
            .await?;

        // Validate we got exactly 3 narratives with idx 0,1,2
        if result.narratives.len() != 3 {
            return Err(LLMError::InvalidResponse(format!(
                "Expected 3 narratives, got {}",
                result.narratives.len()
            )));
        }

        for (i, n) in result.narratives.iter().enumerate() {
            if n.idx != i as i32 {
                return Err(LLMError::InvalidResponse(format!(
                    "Narrative idx mismatch: expected {}, got {}",
                    i, n.idx
                )));
            }
        }

        tracing::info!(
            request_id = %request_id,
            narrative_count = result.narratives.len(),
            prompt_version = %result.meta.prompt_version,
            "Narratives generated successfully"
        );

        Ok(result)
    }

    /// Generate stances for a chosen narrative
    pub async fn generate_stances(
        &self,
        narrative_text: &str,
        lens_text: &str,
        user_id: Option<Uuid>,
        chapter_id: Option<Uuid>,
    ) -> Result<StancesResponse, LLMError> {
        let request_id = Uuid::new_v4().to_string();
        
        tracing::info!(
            request_id = %request_id,
            user_id = ?user_id,
            chapter_id = ?chapter_id,
            "Generating stances"
        );

        let messages = prompts::stances_prompt(narrative_text, lens_text);
        let schema = schemas::stances_schema();

        let result: StancesResponse = self
            .client
            .generate_structured(
                messages,
                schema,
                OPENAI_CONFIG.temperature_stances,
                Some(&request_id),
            )
            .await?;

        // Validate we got 3-6 stances
        if result.stances.len() < 3 || result.stances.len() > 6 {
            return Err(LLMError::InvalidResponse(format!(
                "Expected 3-6 stances, got {}",
                result.stances.len()
            )));
        }

        tracing::info!(
            request_id = %request_id,
            stance_count = result.stances.len(),
            prompt_version = %result.meta.prompt_version,
            "Stances generated successfully"
        );

        Ok(result)
    }

    /// Generate a manifesto from active narratives
    pub async fn generate_manifesto(
        &self,
        active_items: Vec<ManifestoInput>,
        user_id: Option<Uuid>,
    ) -> Result<ManifestoResponse, LLMError> {
        let request_id = Uuid::new_v4().to_string();
        
        tracing::info!(
            request_id = %request_id,
            user_id = ?user_id,
            active_count = active_items.len(),
            "Generating manifesto"
        );

        if active_items.is_empty() {
            return Err(LLMError::BadRequest("No active narratives to generate manifesto".into()));
        }

        let messages = prompts::manifesto_prompt(&active_items);
        let schema = schemas::manifesto_schema();

        let result: ManifestoResponse = self
            .client
            .generate_structured(
                messages,
                schema,
                OPENAI_CONFIG.temperature_manifesto,
                Some(&request_id),
            )
            .await?;

        // Validate manifesto content
        if result.manifesto.lines.len() < 3 || result.manifesto.lines.len() > 6 {
            return Err(LLMError::InvalidResponse(format!(
                "Expected 3-6 manifesto lines, got {}",
                result.manifesto.lines.len()
            )));
        }

        tracing::info!(
            request_id = %request_id,
            line_count = result.manifesto.lines.len(),
            text_length = result.manifesto.text.len(),
            prompt_version = %result.meta.prompt_version,
            "Manifesto generated successfully"
        );

        Ok(result)
    }

    /// Generate an end-of-chapter summary
    pub async fn generate_summary(
        &self,
        input: SummaryInput,
        user_id: Option<Uuid>,
        chapter_id: Option<Uuid>,
    ) -> Result<SummaryResponse, LLMError> {
        let request_id = Uuid::new_v4().to_string();
        
        tracing::info!(
            request_id = %request_id,
            user_id = ?user_id,
            chapter_id = ?chapter_id,
            reflection_count = input.reflections.len(),
            "Generating summary"
        );

        let messages = prompts::summary_prompt(&input);
        let schema = schemas::summary_schema();

        let result: SummaryResponse = self
            .client
            .generate_structured(
                messages,
                schema,
                OPENAI_CONFIG.temperature_summary,
                Some(&request_id),
            )
            .await?;

        tracing::info!(
            request_id = %request_id,
            highlight_count = result.summary.highlights.len(),
            text_length = result.summary.text.len(),
            prompt_version = %result.meta.prompt_version,
            "Summary generated successfully"
        );

        Ok(result)
    }

    /// Health check - verify OpenAI connectivity
    pub async fn health_check(&self) -> Result<HealthCheckResponse, LLMError> {
        let request_id = Uuid::new_v4().to_string();
        
        tracing::debug!(request_id = %request_id, "LLM health check");

        let messages = prompts::health_prompt();
        let schema = schemas::health_schema();

        self.client
            .generate_structured(messages, schema, 0.0, Some(&request_id))
            .await
    }
}

impl Default for LLMService {
    fn default() -> Self {
        Self::new().expect("Failed to create LLM service")
    }
}
