use axum::{extract::{Path, State}, routing::post, Json, Router};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::middleware::AuthUser,
    domain::types::{ReflectionKind, ReflectionSignal},
    error::{AppError, AppResult},
    repo::{chapters_repo, reflections_repo, users_repo},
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
    signal: Option<String>,
}

async fn add_reflection(
    State(st): State<ReflectionsState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AddReflectionReq>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(
        chapter_id = %id,
        user_id = %auth_user.user_id,
        kind = %req.kind, 
        tested = req.tested,
        signal = ?req.signal,
        "POST /chapters/{id}/reflections - Adding reflection"
    );
    
    let chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if chapter.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }

    let kind = match req.kind.as_str() {
        "daily" => ReflectionKind::Daily,
        "end_of_chapter" => ReflectionKind::EndOfChapter,
        _ => return Err(AppError::BadRequest("invalid reflection kind".into())),
    };

    let signal = req.signal.as_deref().map(|s| match s {
        "some" => ReflectionSignal::Some,
        "none" => ReflectionSignal::None,
        _ => ReflectionSignal::Some,
    });

    reflections_repo::create_reflection(
        &st.db,
        id,
        &kind,
        req.tested,
        req.note.as_deref(),
        None,
        signal.as_ref(),
    )
    .await?;

    if let Some(ReflectionSignal::None) = signal {
        tracing::info!(user_id = %chapter.user_id, "Reflection signal is 'none', setting seek eligible");
        users_repo::set_seek_eligible(&st.db, chapter.user_id, true).await?;
    }

    Ok(Json(serde_json::json!({ "ok": true })))
}
