use chrono::{DateTime, NaiveTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::OPENAI_CONFIG;
use crate::domain::types::NotificationKind;
use crate::error::AppResult;
use crate::llm::prompts::ManifestoInput;
use crate::services::{llm_service::LLMService, llm_stub};

pub async fn schedule_chapter_notifications(
    db: &PgPool,
    user_id: Uuid,
    chapter_id: Uuid,
    narrative: &str,
    stances: &[String],
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
) -> AppResult<()> {
    tracing::info!(
        chapter_id = %chapter_id,
        user_id = %user_id,
        starts_at = %starts_at,
        ends_at = %ends_at,
        "Scheduling chapter notifications"
    );
    
    // Generate manifesto using real LLM if configured
    let (manifesto_text, manifesto_lines) = if OPENAI_CONFIG.is_configured() {
        match LLMService::new() {
            Ok(service) => {
                let input = vec![ManifestoInput {
                    narrative_title: "Active Lens".into(),
                    narrative_text: narrative.to_string(),
                    stances: stances.to_vec(),
                }];
                
                match service.generate_manifesto(input, Some(user_id)).await {
                    Ok(response) => {
                        (response.manifesto.text, response.manifesto.lines)
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "LLM manifesto generation failed, using stub");
                        (llm_stub::generate_manifesto(narrative), vec![])
                    }
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "Failed to create LLM service, using stub");
                (llm_stub::generate_manifesto(narrative), vec![])
            }
        }
    } else {
        (llm_stub::generate_manifesto(narrative), vec![])
    };
    
    let mut current_date = starts_at.date_naive();
    let end_date = ends_at.date_naive();

    while current_date <= end_date {
        let morning_time = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
        let evening_time = NaiveTime::from_hms_opt(20, 30, 0).unwrap();

        let morning_dt = current_date.and_time(morning_time).and_utc();
        let evening_dt = current_date.and_time(evening_time).and_utc();

        if morning_dt >= starts_at {
            let primer_payload = serde_json::json!({
                "type": "primer",
                "manifesto": manifesto_text,
                "manifesto_lines": manifesto_lines,
                "narrative": narrative,
                "stances": stances,
            });

            sqlx::query(
                r#"
                INSERT INTO notifications (user_id, lens_chapter_id, kind, due_at, status, payload)
                VALUES ($1, $2, $3, $4, 'pending', $5)
                "#
            )
            .bind(user_id)
            .bind(chapter_id)
            .bind(NotificationKind::DailyPrimer.to_db())
            .bind(morning_dt)
            .bind(primer_payload)
            .execute(db)
            .await?;
        }

        if evening_dt >= starts_at && current_date < end_date {
            let eod_payload = serde_json::json!({
                "type": "eod_reflection",
                "prompt": "How did your lens show up today? Did you test it?",
            });

            sqlx::query(
                r#"
                INSERT INTO notifications (user_id, lens_chapter_id, kind, due_at, status, payload)
                VALUES ($1, $2, $3, $4, 'pending', $5)
                "#
            )
            .bind(user_id)
            .bind(chapter_id)
            .bind(NotificationKind::EodReflection.to_db())
            .bind(evening_dt)
            .bind(eod_payload)
            .execute(db)
            .await?;
        }

        current_date = current_date.succ_opt().unwrap();
    }

    let end_evening = end_date.and_time(NaiveTime::from_hms_opt(20, 30, 0).unwrap()).and_utc();
    let end_chapter_payload = serde_json::json!({
        "type": "end_chapter_prompt",
        "prompt": "Your lens journey has ended. Time to reflect on what you learned.",
    });

    sqlx::query(
        r#"
        INSERT INTO notifications (user_id, lens_chapter_id, kind, due_at, status, payload)
        VALUES ($1, $2, $3, $4, 'pending', $5)
        "#
    )
    .bind(user_id)
    .bind(chapter_id)
    .bind(NotificationKind::EndChapterPrompt.to_db())
    .bind(end_evening)
    .bind(end_chapter_payload)
    .execute(db)
    .await?;

    tracing::info!(chapter_id = %chapter_id, "All notifications scheduled successfully");
    Ok(())
}

pub async fn cancel_chapter_notifications(db: &PgPool, chapter_id: Uuid) -> AppResult<()> {
    tracing::info!(chapter_id = %chapter_id, "Canceling pending notifications");
    
    sqlx::query(
        r#"
        UPDATE notifications
        SET status = 'canceled'
        WHERE lens_chapter_id = $1 AND status = 'pending'
        "#
    )
    .bind(chapter_id)
    .execute(db)
    .await?;

    tracing::info!(chapter_id = %chapter_id, "Pending notifications canceled");
    Ok(())
}

pub async fn process_due_notifications(db: &PgPool) -> AppResult<usize> {
    tracing::debug!("Processing due notifications");
    
    let mut tx = db.begin().await?;

    let notifications: Vec<(Uuid, Uuid, String, serde_json::Value)> = sqlx::query_as(
        r#"
        SELECT id, user_id, kind, payload
        FROM notifications
        WHERE due_at <= now() AND status = 'pending'
        ORDER BY due_at
        FOR UPDATE SKIP LOCKED
        LIMIT 100
        "#
    )
    .fetch_all(&mut *tx)
    .await?;

    let count = notifications.len();

    for (notif_id, user_id, kind, payload) in notifications {
        sqlx::query(
            r#"
            UPDATE notifications
            SET status = 'sent'
            WHERE id = $1
            "#
        )
        .bind(notif_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO notification_outbox (notification_id, user_id, kind, payload)
            VALUES ($1, $2, $3, $4)
            "#
        )
        .bind(notif_id)
        .bind(user_id)
        .bind(kind)
        .bind(payload)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    if count > 0 {
        tracing::info!(processed_count = count, "Notifications processed and moved to outbox");
    }
    
    Ok(count)
}
