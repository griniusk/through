use axum::Router;
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::routes;

pub fn build_router(db: PgPool) -> Router {
    Router::new()
        .merge(routes::health::router())
        .merge(routes::auth::router(db.clone()))
        .merge(routes::home::router(db.clone()))
        .merge(routes::users::router(db.clone()))
        .merge(routes::lenses::router(db.clone()))
        .merge(routes::narratives::router(db.clone()))
        .merge(routes::chapters::router(db.clone()))
        .merge(routes::reflections::router(db.clone()))
        .merge(routes::notifications::router(db.clone()))
        .merge(routes::seek::router(db.clone()))
        .merge(routes::past_chapters::router(db.clone()))
        .merge(routes::llm_health::router(db))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}
