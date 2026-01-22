use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::Manifesto;
use crate::error::AppResult;

pub async fn save_manifesto(
    db: &PgPool,
    user_id: Uuid,
    text: &str,
    lines: &[String],
) -> AppResult<Uuid> {
    tracing::info!(user_id = %user_id, line_count = lines.len(), "Saving manifesto");
    
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO manifestos (user_id, text, lines)
        VALUES ($1, $2, $3)
        RETURNING id
        "#
    )
    .bind(user_id)
    .bind(text)
    .bind(lines)
    .fetch_one(db)
    .await?;

    Ok(id)
}

pub async fn get_latest_manifesto(db: &PgPool, user_id: Uuid) -> AppResult<Option<Manifesto>> {
    let row: Option<(Uuid, Uuid, String, Vec<String>, DateTime<Utc>, DateTime<Utc>)> = sqlx::query_as(
        r#"
        SELECT id, user_id, text, lines, generated_at, created_at
        FROM manifestos
        WHERE user_id = $1
        ORDER BY generated_at DESC
        LIMIT 1
        "#
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, user_id, text, lines, generated_at, created_at)| Manifesto {
        id,
        user_id,
        text,
        lines,
        generated_at,
        created_at,
    }))
}
