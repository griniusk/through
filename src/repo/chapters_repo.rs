use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{LensChapter, Stance};
use crate::domain::types::ChapterState;
use crate::error::AppResult;

pub async fn create_chapter(
    db: &PgPool,
    user_id: Uuid,
    narrative_option_id: Option<Uuid>,
    narrative: &str,
    duration_days: i32,
) -> AppResult<Uuid> {
    tracing::info!(user_id = %user_id, duration_days, "Creating lens chapter");
    
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO lens_chapters (user_id, narrative_option_id, narrative, duration_days, state)
        VALUES ($1, $2, $3, $4, 'draft')
        RETURNING id
        "#
    )
    .bind(user_id)
    .bind(narrative_option_id)
    .bind(narrative)
    .bind(duration_days)
    .fetch_one(db)
    .await?;

    tracing::info!(chapter_id = %id, "Lens chapter created in draft state");
    Ok(id)
}

pub async fn get_chapter(db: &PgPool, id: Uuid) -> AppResult<Option<LensChapter>> {
    let row: Option<(
        Uuid,
        Uuid,
        Option<Uuid>,
        Option<Uuid>,
        String,
        i32,
        String,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        r#"
        SELECT id, user_id, lens_id, narrative_option_id, narrative, duration_days,
               state::text, committed_at, starts_at, ends_at, created_at
        FROM lens_chapters
        WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(
        |(
            id,
            user_id,
            lens_id,
            narrative_option_id,
            narrative,
            duration_days,
            state,
            committed_at,
            starts_at,
            ends_at,
            created_at,
        )| LensChapter {
            id,
            user_id,
            lens_id,
            narrative_option_id,
            narrative,
            duration_days,
            state: ChapterState::from_db(&state),
            committed_at,
            starts_at,
            ends_at,
            created_at,
        },
    ))
}

pub async fn get_active_chapter(db: &PgPool, user_id: Uuid) -> AppResult<Option<LensChapter>> {
    let row: Option<(
        Uuid,
        Uuid,
        Option<Uuid>,
        Option<Uuid>,
        String,
        i32,
        String,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        r#"
        SELECT id, user_id, lens_id, narrative_option_id, narrative, duration_days,
               state::text, committed_at, starts_at, ends_at, created_at
        FROM lens_chapters
        WHERE user_id = $1 AND state::text = 'active'
        ORDER BY starts_at DESC
        LIMIT 1
        "#
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(
        |(
            id,
            user_id,
            lens_id,
            narrative_option_id,
            narrative,
            duration_days,
            state,
            committed_at,
            starts_at,
            ends_at,
            created_at,
        )| LensChapter {
            id,
            user_id,
            lens_id,
            narrative_option_id,
            narrative,
            duration_days,
            state: ChapterState::from_db(&state),
            committed_at,
            starts_at,
            ends_at,
            created_at,
        },
    ))
}

pub async fn list_chapters_by_state(
    db: &PgPool,
    user_id: Uuid,
    state: &ChapterState,
) -> AppResult<Vec<LensChapter>> {
    let rows: Vec<(
        Uuid,
        Uuid,
        Option<Uuid>,
        Option<Uuid>,
        String,
        i32,
        String,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        DateTime<Utc>,
    )> = sqlx::query_as(
        r#"
        SELECT id, user_id, lens_id, narrative_option_id, narrative, duration_days,
               state::text, committed_at, starts_at, ends_at, created_at
        FROM lens_chapters
        WHERE user_id = $1 AND state::text = $2
        ORDER BY created_at DESC
        "#
    )
    .bind(user_id)
    .bind(state.to_db())
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                user_id,
                lens_id,
                narrative_option_id,
                narrative,
                duration_days,
                state,
                committed_at,
                starts_at,
                ends_at,
                created_at,
            )| LensChapter {
                id,
                user_id,
                lens_id,
                narrative_option_id,
                narrative,
                duration_days,
                state: ChapterState::from_db(&state),
                committed_at,
                starts_at,
                ends_at,
                created_at,
            },
        )
        .collect())
}

pub async fn update_chapter_state(
    db: &PgPool,
    id: Uuid,
    new_state: &ChapterState,
    committed_at: Option<DateTime<Utc>>,
    starts_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
) -> AppResult<()> {
    tracing::info!(chapter_id = %id, state = %new_state.to_db(), "Updating chapter state");
    
    sqlx::query(
        r#"
        UPDATE lens_chapters
        SET state = $2::chapter_state,
            committed_at = COALESCE($3, committed_at),
            starts_at = COALESCE($4, starts_at),
            ends_at = COALESCE($5, ends_at)
        WHERE id = $1
        "#
    )
    .bind(id)
    .bind(new_state.to_db())
    .bind(committed_at)
    .bind(starts_at)
    .bind(ends_at)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn save_stances(
    db: &PgPool,
    chapter_id: Uuid,
    stances: &[(i32, String, Option<String>)],
) -> AppResult<()> {
    tracing::info!(chapter_id = %chapter_id, stance_count = stances.len(), "Saving stances");
    
    for (idx, text, riddle) in stances {
        sqlx::query(
            r#"
            INSERT INTO stances (chapter_id, idx, text, riddle)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (chapter_id, idx)
            DO UPDATE SET text = EXCLUDED.text, riddle = EXCLUDED.riddle
            "#
        )
        .bind(chapter_id)
        .bind(idx)
        .bind(text)
        .bind(riddle)
        .execute(db)
        .await?;
    }

    Ok(())
}

pub async fn get_stances(db: &PgPool, chapter_id: Uuid) -> AppResult<Vec<Stance>> {
    let rows: Vec<(Uuid, Uuid, i32, String, Option<String>, DateTime<Utc>)> = sqlx::query_as(
        r#"
        SELECT id, chapter_id, idx, text, riddle, created_at
        FROM stances
        WHERE chapter_id = $1
        ORDER BY idx
        "#
    )
    .bind(chapter_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, lens_chapter_id, idx, text, riddle, created_at)| Stance {
            id,
            lens_chapter_id,
            idx,
            text,
            riddle,
            created_at,
        })
        .collect())
}

pub async fn end_chapter(db: &PgPool, chapter_id: Uuid) -> AppResult<()> {
    tracing::info!(chapter_id = %chapter_id, "Ending chapter");
    
    sqlx::query(
        r#"
        UPDATE lens_chapters
        SET state = 'ended'::chapter_state, ends_at = now()
        WHERE id = $1
        "#
    )
    .bind(chapter_id)
    .execute(db)
    .await?;

    Ok(())
}
