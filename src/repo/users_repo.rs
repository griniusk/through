use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::User;
use crate::error::AppResult;

pub async fn create_user(db: &PgPool) -> AppResult<User> {
    tracing::debug!("Creating new user");
    
    let row: (Uuid, DateTime<Utc>) = sqlx::query_as(
        r#"
        INSERT INTO users DEFAULT VALUES
        RETURNING id, created_at
        "#
    )
    .fetch_one(db)
    .await?;

    let user = User {
        id: row.0,
        created_at: row.1,
    };
    
    tracing::info!(user_id = %user.id, "User created successfully");
    Ok(user)
}

pub async fn get_user(db: &PgPool, id: Uuid) -> AppResult<Option<User>> {
    tracing::debug!(user_id = %id, "Fetching user");
    
    let row: Option<(Uuid, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, created_at FROM users WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    if row.is_some() {
        tracing::debug!(user_id = %id, "User found");
    } else {
        tracing::warn!(user_id = %id, "User not found");
    }
    
    Ok(row.map(|(id, created_at)| User { id, created_at }))
}

pub async fn set_seek_eligible(db: &PgPool, user_id: Uuid, eligible: bool) -> AppResult<()> {
    tracing::info!(user_id = %user_id, eligible, "Setting seek eligibility");
    
    sqlx::query(
        "UPDATE users SET seek_eligible = $2 WHERE id = $1"
    )
    .bind(user_id)
    .bind(eligible)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn is_seek_eligible(db: &PgPool, user_id: Uuid) -> AppResult<bool> {
    let eligible: bool = sqlx::query_scalar(
        "SELECT seek_eligible FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(db)
    .await?;

    Ok(eligible)
}
