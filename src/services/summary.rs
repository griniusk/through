use sqlx::PgPool;
use uuid::Uuid;

use crate::config::OPENAI_CONFIG;
use crate::error::AppResult;
use crate::llm::prompts::{SummaryInput, SummaryReflection};
use crate::services::{llm_service::LLMService, llm_stub};

pub async fn generate_and_save_summary(
    db: &PgPool,
    chapter_id: Uuid,
) -> AppResult<String> {
    tracing::info!(chapter_id = %chapter_id, "Generating summary for chapter");
    
    // Fetch chapter data
    let chapter_data: (Uuid, String, Option<String>) = sqlx::query_as(
        r#"
        SELECT lc.user_id, lc.narrative, l.raw_text
        FROM lens_chapters lc
        LEFT JOIN lenses l ON l.id = lc.lens_id
        WHERE lc.id = $1
        "#
    )
    .bind(chapter_id)
    .fetch_one(db)
    .await?;
    
    let (user_id, narrative, lens_text) = chapter_data;
    let lens_text = lens_text.unwrap_or_default();

    // Fetch stances
    let stances: Vec<String> = sqlx::query_scalar(
        "SELECT text FROM stances WHERE chapter_id = $1 ORDER BY idx"
    )
    .bind(chapter_id)
    .fetch_all(db)
    .await?;

    // Fetch reflections
    let reflections: Vec<(bool, Option<String>)> = sqlx::query_as(
        "SELECT tested, note FROM reflections WHERE chapter_id = $1 ORDER BY created_at ASC"
    )
    .bind(chapter_id)
    .fetch_all(db)
    .await?;

    // Try real LLM if configured
    let content = if OPENAI_CONFIG.is_configured() {
        match LLMService::new() {
            Ok(service) => {
                let input = SummaryInput {
                    lens_text,
                    narrative_text: narrative.clone(),
                    stances,
                    reflections: reflections
                        .iter()
                        .map(|(tested, note)| SummaryReflection {
                            tested: *tested,
                            note: note.clone(),
                        })
                        .collect(),
                };
                
                match service.generate_summary(input, Some(user_id), Some(chapter_id)).await {
                    Ok(response) => {
                        // Format the summary nicely
                        let mut content = format!("# {}\n\n", response.summary.title);
                        content.push_str(&response.summary.text);
                        content.push_str("\n\n## Highlights\n");
                        for h in &response.summary.highlights {
                            content.push_str(&format!("- {}\n", h));
                        }
                        if !response.summary.what_stuck.is_empty() {
                            content.push_str("\n## What Stuck\n");
                            for w in &response.summary.what_stuck {
                                content.push_str(&format!("- {}\n", w));
                            }
                        }
                        if !response.summary.what_changed.is_empty() {
                            content.push_str("\n## What Changed\n");
                            for w in &response.summary.what_changed {
                                content.push_str(&format!("- {}\n", w));
                            }
                        }
                        if !response.summary.next_lens_suggestions.is_empty() {
                            content.push_str("\n## Next Explorations\n");
                            for s in &response.summary.next_lens_suggestions {
                                content.push_str(&format!("- {}\n", s));
                            }
                        }
                        content
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "LLM summary generation failed, using stub");
                        llm_stub::generate_summary(&narrative, &reflections)
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "Failed to create LLM service, using stub");
                llm_stub::generate_summary(&narrative, &reflections)
            }
        }
    } else {
        llm_stub::generate_summary(&narrative, &reflections)
    };

    sqlx::query(
        r#"
        INSERT INTO summary_docs (chapter_id, content)
        VALUES ($1, $2)
        ON CONFLICT (chapter_id) DO UPDATE
          SET content = EXCLUDED.content, created_at = now()
        "#
    )
    .bind(chapter_id)
    .bind(&content)
    .execute(db)
    .await?;

    tracing::info!(chapter_id = %chapter_id, summary_length = content.len(), "Summary generated and saved");
    Ok(content)
}
