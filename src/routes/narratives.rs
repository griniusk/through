use axum::{extract::{Path, State}, routing::post, Json, Router};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    repo::lenses_repo,
    services::llm_stub,
};

#[derive(Clone)]
pub struct NarrativesState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/narratives/{narrative_option_id}/stances", post(generate_stances))
        .with_state(NarrativesState { db })
}

#[derive(Debug, Serialize)]
struct StanceResp {
    idx: i32,
    text: String,
    riddle: Option<String>,
}

#[derive(Debug, Serialize)]
struct GenerateStancesResp {
    stances: Vec<StanceResp>,
}

async fn generate_stances(
    State(st): State<NarrativesState>,
    Path(narrative_option_id): Path<Uuid>,
) -> AppResult<Json<GenerateStancesResp>> {
    tracing::info!(narrative_id = %narrative_option_id, "POST /narratives/{{id}}/stances - Generating stances");
    
    let narrative_option = lenses_repo::get_narrative_option(&st.db, narrative_option_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let stances = llm_stub::generate_stances(&narrative_option.narrative);

    Ok(Json(GenerateStancesResp {
        stances: stances
            .into_iter()
            .map(|s| StanceResp {
                idx: s.idx,
                text: s.text,
                riddle: s.riddle,
            })
            .collect(),
    }))
}
