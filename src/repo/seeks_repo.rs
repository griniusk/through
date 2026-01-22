use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::Seek;
use crate::error::AppResult;

pub async fn create_seek(
    db: &PgPool,
    user_id: Uuid,
    text: &str,
) -> AppResult<Uuid> {
    tracing::info!(user_id = %user_id, "Creating seek invitation");
    
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO seeks (user_id, text, status)
        VALUES ($1, $2, 'pending')
        RETURNING id
        "#
    )
    .bind(user_id)
    .bind(text)
    .fetch_one(db)
    .await?;

    Ok(id)
}

pub async fn get_pending_seek(db: &PgPool, user_id: Uuid) -> AppResult<Option<Seek>> {
    let row: Option<(Uuid, Uuid, String, String, DateTime<Utc>, Option<DateTime<Utc>>)> = sqlx::query_as(
        r#"
        SELECT id, user_id, text, status, created_at, consumed_at
        FROM seeks
        WHERE user_id = $1 AND status = 'pending'
        ORDER BY created_at DESC
        LIMIT 1
        "#
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, user_id, text, status, created_at, consumed_at)| Seek {
        id,
        user_id,
        text,
        status,
        created_at,
        consumed_at,
    }))
}

pub async fn get_seek_by_id(db: &PgPool, seek_id: Uuid) -> AppResult<Option<Seek>> {
    let row: Option<(Uuid, Uuid, String, String, DateTime<Utc>, Option<DateTime<Utc>>)> = sqlx::query_as(
        r#"
        SELECT id, user_id, text, status, created_at, consumed_at
        FROM seeks
        WHERE id = $1
        "#
    )
    .bind(seek_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, user_id, text, status, created_at, consumed_at)| Seek {
        id,
        user_id,
        text,
        status,
        created_at,
        consumed_at,
    }))
}

pub async fn consume_seek(
    db: &PgPool,
    seek_id: Uuid,
    status: &str,
) -> AppResult<()> {
    tracing::info!(seek_id = %seek_id, status, "Consuming seek");
    
    sqlx::query(
        r#"
        UPDATE seeks
        SET status = $2, consumed_at = now()
        WHERE id = $1
        "#
    )
    .bind(seek_id)
    .bind(status)
    .execute(db)
    .await?;

    Ok(())
}
