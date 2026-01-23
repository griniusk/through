use axum::{extract::{Path, State}, routing::post, Json, Router};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::middleware::AuthUser,
    error::{AppError, AppResult},
    repo::{seeks_repo, users_repo},
};

#[derive(Clone)]
pub struct SeekState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/seek/{id}/open", post(open_seek))
        .route("/seek/{id}/ignore", post(ignore_seek))
        .with_state(SeekState { db })
}

async fn open_seek(
    State(st): State<SeekState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(seek_id = %id, user_id = %auth_user.user_id, "POST /seek/{id}/open - Opening seek");
    
    let seek = seeks_repo::get_seek_by_id(&st.db, id).await?
        .ok_or(AppError::NotFound)?;
    
    if seek.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }
    
    if seek.status != "pending" {
        return Err(AppError::BadRequest("seek already consumed".into()));
    }
    
    seeks_repo::consume_seek(&st.db, id, "opened").await?;
    users_repo::set_seek_eligible(&st.db, seek.user_id, false).await?;
    
    tracing::info!(seek_id = %id, user_id = %seek.user_id, "Seek opened and eligibility cleared");
    
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn ignore_seek(
    State(st): State<SeekState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(seek_id = %id, user_id = %auth_user.user_id, "POST /seek/{id}/ignore - Ignoring seek");
    
    let seek = seeks_repo::get_seek_by_id(&st.db, id).await?
        .ok_or(AppError::NotFound)?;
    
    if seek.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }
    
    if seek.status != "pending" {
        return Err(AppError::BadRequest("seek already consumed".into()));
    }
    
    seeks_repo::consume_seek(&st.db, id, "ignored").await?;
    users_repo::set_seek_eligible(&st.db, seek.user_id, false).await?;
    
    tracing::info!(seek_id = %id, user_id = %seek.user_id, "Seek ignored and eligibility cleared");
    
    Ok(Json(serde_json::json!({ "ok": true })))
}
