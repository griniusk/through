use axum::{extract::{Query, State}, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::OPENAI_CONFIG,
    domain::types::ChapterState,
    error::AppResult,
    llm::prompts::ManifestoInput,
    repo::{chapters_repo, manifestos_repo, seeks_repo, users_repo},
    services::{llm_service::LLMService, llm_stub},
};

#[derive(Clone)]
pub struct HomeState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/home", get(get_home))
        .with_state(HomeState { db })
}

#[derive(Debug, Deserialize)]
struct HomeQuery {
    user_id: Uuid,
}

#[derive(Debug, Serialize)]
struct HomeResp {
    manifesto: Option<ManifestoResp>,
    active_chapters: Vec<ActiveChapterResp>,
    past_chapters_available: bool,
    seek_card: Option<SeekCardResp>,
}

#[derive(Debug, Serialize)]
struct ManifestoResp {
    text: String,
    lines: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ActiveChapterResp {
    id: Uuid,
    narrative: String,
    stances: Vec<String>,
    created_at: String,
}

#[derive(Debug, Serialize)]
struct SeekCardResp {
    id: Uuid,
    text: String,
}

async fn get_home(
    State(st): State<HomeState>,
    Query(query): Query<HomeQuery>,
) -> AppResult<Json<HomeResp>> {
    tracing::info!(user_id = %query.user_id, "GET /home - Fetching home screen");
    
    let active_chapters = chapters_repo::list_chapters_by_state(
        &st.db,
        query.user_id,
        &ChapterState::Active,
    )
    .await?;

    let mut manifesto_resp = None;
    
    if !active_chapters.is_empty() {
        let mut manifesto_inputs = Vec::new();
        
        for chapter in &active_chapters {
            let stances = chapters_repo::get_stances(&st.db, chapter.id).await?;
            let stance_texts: Vec<String> = stances.iter().map(|s| s.text.clone()).collect();
            
            manifesto_inputs.push(ManifestoInput {
                narrative_title: "Active Lens".into(),
                narrative_text: chapter.narrative.clone(),
                stances: stance_texts,
            });
        }

        let (manifesto_text, manifesto_lines) = if OPENAI_CONFIG.is_configured() {
            match LLMService::new() {
                Ok(service) => {
                    match service.generate_manifesto(manifesto_inputs.clone(), Some(query.user_id)).await {
                        Ok(response) => {
                            (response.manifesto.text, response.manifesto.lines)
                        }
                        Err(e) => {
                            tracing::warn!(error = %e, "LLM manifesto generation failed, using stub");
                            let stub_text = llm_stub::generate_manifesto(&active_chapters[0].narrative);
                            (stub_text, vec![])
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!(error = %e, "Failed to create LLM service, using stub");
                    let stub_text = llm_stub::generate_manifesto(&active_chapters[0].narrative);
                    (stub_text, vec![])
                }
            }
        } else {
            let stub_text = llm_stub::generate_manifesto(&active_chapters[0].narrative);
            (stub_text, vec![])
        };

        manifestos_repo::save_manifesto(
            &st.db,
            query.user_id,
            &manifesto_text,
            &manifesto_lines,
        )
        .await?;

        manifesto_resp = Some(ManifestoResp {
            text: manifesto_text,
            lines: manifesto_lines,
        });
    }

    let active_chapters_resp: Vec<ActiveChapterResp> = {
        let mut resp = Vec::new();
        for chapter in &active_chapters {
            let stances = chapters_repo::get_stances(&st.db, chapter.id).await?;
            let stance_texts: Vec<String> = stances.iter().map(|s| s.text.clone()).collect();
            
            resp.push(ActiveChapterResp {
                id: chapter.id,
                narrative: chapter.narrative.clone(),
                stances: stance_texts,
                created_at: chapter.created_at.to_rfc3339(),
            });
        }
        resp
    };

    let seek_eligible = users_repo::is_seek_eligible(&st.db, query.user_id).await?;
    let mut seek_card = None;
    
    if seek_eligible {
        let pending_seek = seeks_repo::get_pending_seek(&st.db, query.user_id).await?;
        
        if let Some(seek) = pending_seek {
            seek_card = Some(SeekCardResp {
                id: seek.id,
                text: seek.text,
            });
        } else {
            let seek_text = "What if you explored something completely different?";
            let seek_id = seeks_repo::create_seek(&st.db, query.user_id, seek_text).await?;
            
            seek_card = Some(SeekCardResp {
                id: seek_id,
                text: seek_text.to_string(),
            });
        }
    }

    let past_chapters = chapters_repo::list_chapters_by_state(
        &st.db,
        query.user_id,
        &ChapterState::Ended,
    )
    .await?;
    let past_chapters_available = !past_chapters.is_empty();

    Ok(Json(HomeResp {
        manifesto: manifesto_resp,
        active_chapters: active_chapters_resp,
        past_chapters_available,
        seek_card,
    }))
}
