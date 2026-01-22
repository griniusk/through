use axum::{extract::{Query, State}, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::types::ChapterState,
    error::AppResult,
    repo::chapters_repo,
};

#[derive(Clone)]
pub struct PastChaptersState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/past-chapters", get(get_past_chapters))
        .with_state(PastChaptersState { db })
}

#[derive(Debug, Deserialize)]
struct PastChaptersQuery {
    user_id: Uuid,
}

#[derive(Debug, Serialize)]
struct PastChapterResp {
    id: Uuid,
    narrative: String,
    duration_days: i32,
    started_at: Option<String>,
    ended_at: Option<String>,
    created_at: String,
}

async fn get_past_chapters(
    State(st): State<PastChaptersState>,
    Query(query): Query<PastChaptersQuery>,
) -> AppResult<Json<Vec<PastChapterResp>>> {
    tracing::info!(user_id = %query.user_id, "GET /past-chapters - Fetching past chapters");
    
    let chapters = chapters_repo::list_chapters_by_state(
        &st.db,
        query.user_id,
        &ChapterState::Ended,
    )
    .await?;

    let resp: Vec<PastChapterResp> = chapters
        .into_iter()
        .map(|c| PastChapterResp {
            id: c.id,
            narrative: c.narrative,
            duration_days: c.duration_days,
            started_at: c.starts_at.map(|dt| dt.to_rfc3339()),
            ended_at: c.ends_at.map(|dt| dt.to_rfc3339()),
            created_at: c.created_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(resp))
}
