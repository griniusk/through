use axum::{extract::{Query, State}, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppResult,
    repo::notifications_repo,
};

#[derive(Clone)]
pub struct NotificationsState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/notifications/outbox", get(get_outbox))
        .with_state(NotificationsState { db })
}

#[derive(Debug, Deserialize)]
struct OutboxQuery {
    user_id: Uuid,
    #[serde(default = "default_limit")]
    limit: i64,
}

fn default_limit() -> i64 {
    50
}

#[derive(Debug, Serialize)]
struct OutboxItem {
    id: Uuid,
    kind: String,
    payload: serde_json::Value,
    created_at: String,
}

async fn get_outbox(
    State(st): State<NotificationsState>,
    Query(query): Query<OutboxQuery>,
) -> AppResult<Json<Vec<OutboxItem>>> {
    tracing::debug!(user_id = %query.user_id, limit = query.limit, "GET /notifications/outbox - Polling outbox");
    
    let limit = query.limit.min(100);
    let items = notifications_repo::get_user_outbox(&st.db, query.user_id, limit).await?;

    Ok(Json(
        items
            .into_iter()
            .map(|item| OutboxItem {
                id: item.id,
                kind: item.kind,
                payload: item.payload,
                created_at: item.created_at.to_rfc3339(),
            })
            .collect(),
    ))
}
