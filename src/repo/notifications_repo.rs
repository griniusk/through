use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::NotificationOutbox;
use crate::error::AppResult;

pub async fn get_user_outbox(
    db: &PgPool,
    user_id: Uuid,
    limit: i64,
) -> AppResult<Vec<NotificationOutbox>> {
    let rows: Vec<(Uuid, Uuid, Uuid, String, serde_json::Value, DateTime<Utc>)> =
        sqlx::query_as(
            r#"
            SELECT id, notification_id, user_id, kind, payload, created_at
            FROM notification_outbox
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|(id, notification_id, user_id, kind, payload, created_at)| {
            NotificationOutbox {
                id,
                notification_id,
                user_id,
                kind,
                payload,
                created_at,
            }
        })
        .collect())
}
