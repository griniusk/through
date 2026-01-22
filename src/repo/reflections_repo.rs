use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::Reflection;
use crate::domain::types::ReflectionKind;
use crate::error::AppResult;

pub async fn create_reflection(
    db: &PgPool,
    chapter_id: Uuid,
    kind: &ReflectionKind,
    tested: bool,
    note: Option<&str>,
    tags: Option<Vec<String>>,
) -> AppResult<Uuid> {
    tracing::info!(chapter_id = %chapter_id, kind = kind.to_db(), tested, has_note = note.is_some(), "Creating reflection");
    
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO reflections (chapter_id, kind, tested, note, tags)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#
    )
    .bind(chapter_id)
    .bind(kind.to_db())
    .bind(tested)
    .bind(note)
    .bind(tags)
    .fetch_one(db)
    .await?;

    Ok(id)
}

pub async fn get_reflections(db: &PgPool, chapter_id: Uuid) -> AppResult<Vec<Reflection>> {
    let rows: Vec<(
        Uuid,
        Uuid,
        String,
        bool,
        Option<String>,
        Option<Vec<String>>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        r#"
        SELECT id, chapter_id, kind, tested, note, tags, created_at
        FROM reflections
        WHERE chapter_id = $1
        ORDER BY created_at ASC
        "#
    )
    .bind(chapter_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, chapter_id, kind, tested, note, tags, created_at)| Reflection {
            id,
            chapter_id,
            kind: ReflectionKind::from_db(&kind),
            tested,
            note,
            tags,
            created_at,
        })
        .collect())
}
