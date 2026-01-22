use axum::{extract::State, routing::get, Json, Router};
use serde::Serialize;
use sqlx::PgPool;

use crate::config::llm_health_enabled;
use crate::error::{AppError, AppResult};
use crate::services::llm_service::LLMService;

#[derive(Clone)]
pub struct LLMHealthState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/llm/health", get(llm_health_check))
        .with_state(LLMHealthState { db })
}

#[derive(Debug, Serialize)]
struct LLMHealthResponse {
    ok: bool,
    configured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

async fn llm_health_check(
    State(_st): State<LLMHealthState>,
) -> AppResult<Json<LLMHealthResponse>> {
    // Only allow if explicitly enabled
    if !llm_health_enabled() {
        return Err(AppError::NotFound);
    }

    let service = match LLMService::new() {
        Ok(s) => s,
        Err(e) => {
            return Ok(Json(LLMHealthResponse {
                ok: false,
                configured: false,
                error: Some(e.to_string()),
            }));
        }
    };

    if !service.is_configured() {
        return Ok(Json(LLMHealthResponse {
            ok: false,
            configured: false,
            error: Some("OpenAI API key not configured".into()),
        }));
    }

    match service.health_check().await {
        Ok(response) => Ok(Json(LLMHealthResponse {
            ok: response.ok,
            configured: true,
            error: None,
        })),
        Err(e) => {
            tracing::warn!(error = %e, "LLM health check failed");
            Ok(Json(LLMHealthResponse {
                ok: false,
                configured: true,
                error: Some(e.to_string()),
            }))
        }
    }
}
