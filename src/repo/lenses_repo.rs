use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::NarrativeOption;
use crate::error::AppResult;

pub async fn create_lens(
    db: &PgPool,
    user_id: Uuid,
    raw_text: &str,
    source: Option<&str>,
) -> AppResult<Uuid> {
    tracing::info!(user_id = %user_id, text_length = raw_text.len(), source = ?source, "Creating lens");
    
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO lenses (user_id, raw_text, source)
        VALUES ($1, $2, $3)
        RETURNING id
        "#
    )
    .bind(user_id)
    .bind(raw_text)
    .bind(source)
    .fetch_one(db)
    .await?;

    tracing::info!(lens_id = %id, "Lens created");
    Ok(id)
}

pub async fn create_narrative_options(
    db: &PgPool,
    lens_id: Uuid,
    narratives: &[String],
) -> AppResult<Vec<NarrativeOption>> {
    tracing::debug!(lens_id = %lens_id, count = narratives.len(), "Creating narrative options");
    
    let mut options = Vec::new();

    for (idx, narrative) in narratives.iter().enumerate() {
        let row: (Uuid, DateTime<Utc>) = sqlx::query_as(
            r#"
            INSERT INTO narrative_options (lens_id, idx, narrative)
            VALUES ($1, $2, $3)
            RETURNING id, created_at
            "#
        )
        .bind(lens_id)
        .bind(idx as i32)
        .bind(narrative)
        .fetch_one(db)
        .await?;

        options.push(NarrativeOption {
            id: row.0,
            lens_id,
            idx: idx as i32,
            narrative: narrative.clone(),
            created_at: row.1,
        });
    }

    Ok(options)
}

pub async fn get_narrative_option(
    db: &PgPool,
    id: Uuid,
) -> AppResult<Option<NarrativeOption>> {
    let row: Option<(Uuid, Uuid, i32, String, DateTime<Utc>)> = sqlx::query_as(
        r#"
        SELECT id, lens_id, idx, narrative, created_at
        FROM narrative_options
        WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, lens_id, idx, narrative, created_at)| {
        NarrativeOption {
            id,
            lens_id,
            idx,
            narrative,
            created_at,
        }
    }))
}
