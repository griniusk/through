use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::Reflection;
use crate::domain::types::{ReflectionKind, ReflectionSignal};
use crate::error::AppResult;

pub async fn create_reflection(
    db: &PgPool,
    chapter_id: Uuid,
    kind: &ReflectionKind,
    tested: bool,
    note: Option<&str>,
    tags: Option<Vec<String>>,
    signal: Option<&ReflectionSignal>,
) -> AppResult<Uuid> {
    tracing::info!(
        chapter_id = %chapter_id, 
        kind = kind.to_db(), 
        tested, 
        has_note = note.is_some(),
        signal = ?signal.map(|s| s.to_db()),
        "Creating reflection"
    );
    
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO reflections (chapter_id, kind, tested, note, tags, signal)
        VALUES ($1, $2, $3, $4, $5, $6::reflection_signal)
        RETURNING id
        "#
    )
    .bind(chapter_id)
    .bind(kind.to_db())
    .bind(tested)
    .bind(note)
    .bind(tags)
    .bind(signal.map(|s| s.to_db()))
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
        Option<String>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        r#"
        SELECT id, chapter_id, kind, tested, note, tags, signal::text, created_at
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
        .map(|(id, chapter_id, kind, tested, note, tags, signal, created_at)| Reflection {
            id,
            chapter_id,
            kind: ReflectionKind::from_db(&kind),
            tested,
            note,
            tags,
            signal: signal.as_deref().map(ReflectionSignal::from_db),
            created_at,
        })
        .collect())
}
