use axum::{extract::{Path, State}, routing::post, Json, Router};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::types::ReflectionKind,
    error::{AppError, AppResult},
    repo::{chapters_repo, reflections_repo},
};

#[derive(Clone)]
pub struct ReflectionsState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/chapters/{id}/reflections", post(add_reflection))
        .with_state(ReflectionsState { db })
}

#[derive(Debug, Deserialize)]
struct AddReflectionReq {
    kind: String,
    tested: bool,
    note: Option<String>,
}

async fn add_reflection(
    State(st): State<ReflectionsState>,
    Path(id): Path<Uuid>,
    Json(req): Json<AddReflectionReq>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(block_id = %id, kind = %req.kind, tested = req.tested, "POST /blocks/{id}/reflections - Adding reflection");
    
    let _chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    let kind = match req.kind.as_str() {
        "daily" => ReflectionKind::Daily,
        "end_of_chapter" => ReflectionKind::EndOfChapter,
        _ => return Err(AppError::BadRequest("invalid reflection kind".into())),
    };

    reflections_repo::create_reflection(
        &st.db,
        id,
        &kind,
        req.tested,
        req.note.as_deref(),
        None,
    )
    .await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}
