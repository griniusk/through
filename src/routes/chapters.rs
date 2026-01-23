use axum::{extract::{Path, Query, State}, routing::{get, post}, Json, Router};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::middleware::AuthUser,
    domain::types::ChapterState,
    error::{AppError, AppResult},
    repo::{chapters_repo, lenses_repo, reflections_repo},
    services::{scheduling, summary},
};

#[derive(Clone)]
pub struct ChaptersState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/chapters", post(create_chapter).get(list_chapters))
        .route("/chapters/active", get(get_active_chapter))
        .route("/chapters/{id}", get(get_chapter))
        .route("/chapters/{id}/stances", post(add_stances))
        .route("/chapters/{id}/commit", post(commit_chapter))
        .route("/chapters/{id}/end", post(end_chapter))
        .route("/chapters/{id}/close", post(close_chapter))
        .with_state(ChaptersState { db })
}

#[derive(Debug, Deserialize)]
struct CreateChapterReq {
    narrative_option_id: Uuid,
    duration_days: i32,
}

#[derive(Debug, Serialize)]
struct ChapterResp {
    id: Uuid,
    user_id: Uuid,
    narrative: String,
    duration_days: i32,
    state: String,
    committed_at: Option<String>,
    starts_at: Option<String>,
    ends_at: Option<String>,
}

async fn create_chapter(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Json(req): Json<CreateChapterReq>,
) -> AppResult<Json<ChapterResp>> {
    tracing::info!(user_id = %auth_user.user_id, narrative_id = %req.narrative_option_id, duration = req.duration_days, "POST /chapters - Creating draft chapter");
    
    if req.duration_days <= 0 || req.duration_days > 365 {
        return Err(AppError::BadRequest("duration_days must be 1-365".into()));
    }

    let narrative_option = lenses_repo::get_narrative_option(&st.db, req.narrative_option_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let chapter_id = chapters_repo::create_chapter(
        &st.db,
        auth_user.user_id,
        Some(req.narrative_option_id),
        &narrative_option.narrative,
        req.duration_days,
    )
    .await?;

    let chapter = chapters_repo::get_chapter(&st.db, chapter_id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(chapter_to_resp(&chapter)))
}

#[derive(Debug, Deserialize)]
struct AddStancesReq {
    stances: Vec<StanceInput>,
}

#[derive(Debug, Deserialize)]
struct StanceInput {
    idx: i32,
    text: String,
    riddle: Option<String>,
}

async fn add_stances(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AddStancesReq>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(chapter_id = %id, user_id = %auth_user.user_id, stance_count = req.stances.len(), "POST /chapters/{id}/stances - Adding stances");
    
    if req.stances.is_empty() || req.stances.len() > 10 {
        return Err(AppError::BadRequest("stances must be 1-10".into()));
    }

    let chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if chapter.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }

    if chapter.state != ChapterState::Draft {
        return Err(AppError::BadRequest("can only add stances in draft state".into()));
    }

    let stances_data: Vec<(i32, String, Option<String>)> = req
        .stances
        .into_iter()
        .map(|s| (s.idx, s.text, s.riddle))
        .collect();

    chapters_repo::save_stances(&st.db, id, &stances_data).await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
struct CommitChapterReq {
    starts_at: Option<DateTime<Utc>>,
}

async fn commit_chapter(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CommitChapterReq>,
) -> AppResult<Json<ChapterResp>> {
    tracing::info!(chapter_id = %id, user_id = %auth_user.user_id, "POST /chapters/{id}/commit - Committing chapter to active state");
    
    let chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if chapter.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }

    if chapter.state != ChapterState::Draft {
        return Err(AppError::BadRequest("can only commit draft chapters".into()));
    }

    let stances = chapters_repo::get_stances(&st.db, id).await?;
    if stances.is_empty() {
        return Err(AppError::BadRequest("add stances before commit".into()));
    }

    let existing_active = chapters_repo::get_active_chapter(&st.db, chapter.user_id).await?;
    if let Some(active_chapter) = existing_active {
        chapters_repo::end_chapter(&st.db, active_chapter.id).await?;
        scheduling::cancel_chapter_notifications(&st.db, active_chapter.id).await?;
    }

    let starts_at = req.starts_at.unwrap_or_else(Utc::now);
    let ends_at = starts_at + Duration::days(chapter.duration_days as i64);
    let committed_at = Utc::now();

    chapters_repo::update_chapter_state(
        &st.db,
        id,
        &ChapterState::Active,
        Some(committed_at),
        Some(starts_at),
        Some(ends_at),
    )
    .await?;

    let stance_texts: Vec<String> = stances.iter().map(|s| s.text.clone()).collect();
    scheduling::schedule_chapter_notifications(
        &st.db,
        chapter.user_id,
        id,
        &chapter.narrative,
        &stance_texts,
        starts_at,
        ends_at,
    )
    .await?;

    let updated_chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(chapter_to_resp(&updated_chapter)))
}

#[derive(Debug, Deserialize)]
struct EndChapterReq {
    note: Option<String>,
}

#[derive(Debug, Serialize)]
struct EndChapterResp {
    summary_doc_id: Uuid,
    content: String,
}

async fn end_chapter(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<EndChapterReq>,
) -> AppResult<Json<EndChapterResp>> {
    tracing::info!(chapter_id = %id, user_id = %auth_user.user_id, has_note = req.note.is_some(), "POST /chapters/{id}/end - Ending chapter and generating summary");
    
    let chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if chapter.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }

    if chapter.state == ChapterState::Ended {
        return Err(AppError::BadRequest("chapter already ended".into()));
    }

    chapters_repo::end_chapter(&st.db, id).await?;
    scheduling::cancel_chapter_notifications(&st.db, id).await?;

    if let Some(note) = req.note {
        use crate::domain::types::ReflectionKind;
        reflections_repo::create_reflection(
            &st.db,
            id,
            &ReflectionKind::EndOfChapter,
            false,
            Some(&note),
            None,
            None,
        )
        .await?;
    }

    let content = summary::generate_and_save_summary(&st.db, id).await?;

    let summary_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM summary_docs WHERE chapter_id = $1"
    )
    .bind(id)
    .fetch_one(&st.db)
    .await?;

    Ok(Json(EndChapterResp {
        summary_doc_id: summary_id,
        content,
    }))
}

async fn get_chapter(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ChapterWithDetailsResp>> {
    tracing::debug!(chapter_id = %id, user_id = %auth_user.user_id, "GET /chapters/{id} - Fetching chapter details");
    
    let chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if chapter.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }

    let stances = chapters_repo::get_stances(&st.db, id).await?;
    let reflections = reflections_repo::get_reflections(&st.db, id).await?;

    let summary = sqlx::query_as::<_, (String,)>(
        "SELECT content FROM summary_docs WHERE chapter_id = $1"
    )
    .bind(id)
    .fetch_optional(&st.db)
    .await?
    .map(|(content,)| content);

    Ok(Json(ChapterWithDetailsResp {
        chapter: chapter_to_resp(&chapter),
        stances: stances
            .into_iter()
            .map(|s| StanceResp {
                id: s.id,
                idx: s.idx,
                text: s.text,
                riddle: s.riddle,
            })
            .collect(),
        reflections: reflections
            .into_iter()
            .map(|r| ReflectionResp {
                id: r.id,
                kind: format!("{:?}", r.kind).to_lowercase(),
                tested: r.tested,
                note: r.note,
                created_at: r.created_at.to_rfc3339(),
            })
            .collect(),
        summary,
    }))
}

#[derive(Debug, Deserialize)]
struct ListChaptersQuery {
    state: Option<String>,
}

async fn list_chapters(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Query(query): Query<ListChaptersQuery>,
) -> AppResult<Json<Vec<ChapterResp>>> {
    tracing::debug!(user_id = %auth_user.user_id, state = ?query.state, "GET /chapters - Listing chapters");
    
    let state = query
        .state
        .as_deref()
        .map(ChapterState::from_db)
        .unwrap_or(ChapterState::Ended);

    let chapters = chapters_repo::list_chapters_by_state(&st.db, auth_user.user_id, &state).await?;

    Ok(Json(chapters.into_iter().map(|c| chapter_to_resp(&c)).collect()))
}


#[derive(Debug, Serialize)]
struct ActiveChapterResp {
    chapter: Option<ChapterResp>,
    stances: Vec<StanceResp>,
}

async fn get_active_chapter(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
) -> AppResult<Json<ActiveChapterResp>> {
    tracing::debug!(user_id = %auth_user.user_id, "GET /chapters/active - Fetching active chapter");
    
    let chapter = chapters_repo::get_active_chapter(&st.db, auth_user.user_id).await?;

    if let Some(chapter) = chapter {
        let stances = chapters_repo::get_stances(&st.db, chapter.id).await?;

        Ok(Json(ActiveChapterResp {
            chapter: Some(chapter_to_resp(&chapter)),
            stances: stances
                .into_iter()
                .map(|s| StanceResp {
                    id: s.id,
                    idx: s.idx,
                    text: s.text,
                    riddle: s.riddle,
                })
                .collect(),
        }))
    } else {
        Ok(Json(ActiveChapterResp {
            chapter: None,
            stances: vec![],
        }))
    }
}

#[derive(Debug, Serialize)]
struct StanceResp {
    id: Uuid,
    idx: i32,
    text: String,
    riddle: Option<String>,
}

#[derive(Debug, Serialize)]
struct ReflectionResp {
    id: Uuid,
    kind: String,
    tested: bool,
    note: Option<String>,
    created_at: String,
}

#[derive(Debug, Serialize)]
struct ChapterWithDetailsResp {
    chapter: ChapterResp,
    stances: Vec<StanceResp>,
    reflections: Vec<ReflectionResp>,
    summary: Option<String>,
}

async fn close_chapter(
    State(st): State<ChaptersState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(chapter_id = %id, user_id = %auth_user.user_id, "POST /chapters/{id}/close - Closing chapter");
    
    let chapter = chapters_repo::get_chapter(&st.db, id)
        .await?
        .ok_or(AppError::NotFound)?;

    if chapter.user_id != auth_user.user_id {
        return Err(AppError::NotFound);
    }

    if chapter.state == ChapterState::Ended {
        return Err(AppError::BadRequest("chapter already ended".into()));
    }

    chapters_repo::end_chapter(&st.db, id).await?;
    scheduling::cancel_chapter_notifications(&st.db, id).await?;

    tracing::info!(chapter_id = %id, "Chapter closed successfully");
    Ok(Json(serde_json::json!({ "ok": true })))
}

fn chapter_to_resp(chapter: &crate::domain::models::LensChapter) -> ChapterResp {
    ChapterResp {
        id: chapter.id,
        user_id: chapter.user_id,
        narrative: chapter.narrative.clone(),
        duration_days: chapter.duration_days,
        state: chapter.state.to_db().to_string(),
        committed_at: chapter.committed_at.map(|dt| dt.to_rfc3339()),
        starts_at: chapter.starts_at.map(|dt| dt.to_rfc3339()),
        ends_at: chapter.ends_at.map(|dt| dt.to_rfc3339()),
    }
}
