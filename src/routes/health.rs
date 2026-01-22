use axum::{routing::get, Json, Router};
use crate::models::Health;

pub fn router() -> Router {
    Router::new().route("/health", get(|| async { Json(Health { ok: true }) }))
}
