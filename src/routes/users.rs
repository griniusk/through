use axum::{extract::{Path, State}, routing::{get, post}, Json, Router};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    repo::users_repo,
};

#[derive(Clone)]
pub struct UsersState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/users", post(create_user))
        .route("/users/{id}", get(get_user))
        .with_state(UsersState { db })
}

#[derive(Debug, Serialize)]
struct CreateUserResp {
    id: Uuid,
}

async fn create_user(State(st): State<UsersState>) -> AppResult<Json<CreateUserResp>> {
    tracing::debug!("POST /users - Creating new user");
    let user = users_repo::create_user(&st.db).await?;
    Ok(Json(CreateUserResp { id: user.id }))
}

#[derive(Debug, Serialize)]
struct GetUserResp {
    id: Uuid,
    created_at: String,
}

async fn get_user(
    State(st): State<UsersState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<GetUserResp>> {
    tracing::debug!(user_id = %id, "GET /users/{id}");
    let user = users_repo::get_user(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(GetUserResp {
        id: user.id,
        created_at: user.created_at.to_rfc3339(),
    }))
}
