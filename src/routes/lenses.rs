use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::OPENAI_CONFIG,
    error::AppResult,
    repo::lenses_repo,
    services::{llm_service::LLMService, llm_stub},
};

#[derive(Clone)]
pub struct LensesState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/lenses", post(create_lens))
        .with_state(LensesState { db })
}

#[derive(Debug, Deserialize)]
struct CreateLensReq {
    user_id: Uuid,
    raw_text: String,
    source: Option<String>,
}

#[derive(Debug, Serialize)]
struct NarrativeOptionResp {
    id: Uuid,
    idx: i32,
    title: Option<String>,
    narrative: String,
    tone_tags: Option<Vec<String>>,
    guardrails: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
struct CreateLensResp {
    lens_id: Uuid,
    narratives: Vec<NarrativeOptionResp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    llm_used: Option<bool>,
}

async fn create_lens(
    State(st): State<LensesState>,
    Json(req): Json<CreateLensReq>,
) -> AppResult<Json<CreateLensResp>> {
    tracing::info!(user_id = %req.user_id, text_length = req.raw_text.len(), "POST /lenses - Creating lens with narratives");
    
    let lens_id = lenses_repo::create_lens(
        &st.db,
        req.user_id,
        &req.raw_text,
        req.source.as_deref(),
    )
    .await?;

    // Try real LLM if configured, otherwise fallback to stub
    let (narrative_texts, llm_used) = if OPENAI_CONFIG.is_configured() {
        match LLMService::new() {
            Ok(service) => {
                match service.generate_narratives(&req.raw_text, Some(req.user_id)).await {
                    Ok(response) => {
                        let texts: Vec<String> = response
                            .narratives
                            .iter()
                            .map(|n| n.narrative.clone())
                            .collect();
                        (texts, true)
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "LLM narrative generation failed, using stub");
                        (llm_stub::generate_narratives(&req.raw_text), false)
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "Failed to create LLM service, using stub");
                (llm_stub::generate_narratives(&req.raw_text), false)
            }
        }
    } else {
        tracing::debug!("OpenAI not configured, using stub");
        (llm_stub::generate_narratives(&req.raw_text), false)
    };

    let narrative_options = lenses_repo::create_narrative_options(
        &st.db,
        lens_id,
        &narrative_texts,
    )
    .await?;

    Ok(Json(CreateLensResp {
        lens_id,
        narratives: narrative_options
            .into_iter()
            .map(|n| NarrativeOptionResp {
                id: n.id,
                idx: n.idx,
                title: None, // TODO: Store title from LLM response
                narrative: n.narrative,
                tone_tags: None, // TODO: Store from LLM response
                guardrails: None, // TODO: Store from LLM response
            })
            .collect(),
        llm_used: Some(llm_used),
    }))
}
