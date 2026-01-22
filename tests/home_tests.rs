use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn test_home_empty_state(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    let app = through::app::build_router(pool.clone());
    
    let response = axum_test::TestServer::new(app)
        .unwrap()
        .get(&format!("/home?user_id={}", user_id))
        .await;

    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["manifesto"].is_null());
    assert_eq!(body["active_chapters"].as_array().unwrap().len(), 0);
    assert_eq!(body["past_chapters_available"], false);
    assert!(body["seek_card"].is_null());
}

#[sqlx::test]
async fn test_home_with_active_chapter(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    let lens_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO lenses (user_id, raw_text) VALUES ($1, 'test lens') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let narrative_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO narrative_options (lens_id, idx, narrative) VALUES ($1, 0, 'test narrative') RETURNING id"
    )
    .bind(lens_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let chapter_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO lens_chapters (user_id, lens_id, narrative_option_id, narrative, duration_days, state) 
         VALUES ($1, $2, $3, 'test narrative', 14, 'active') RETURNING id"
    )
    .bind(user_id)
    .bind(lens_id)
    .bind(narrative_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO stances (chapter_id, idx, text) VALUES ($1, 0, 'test stance')"
    )
    .bind(chapter_id)
    .execute(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    
    let response = axum_test::TestServer::new(app)
        .unwrap()
        .get(&format!("/home?user_id={}", user_id))
        .await;

    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["manifesto"].is_object());
    assert_eq!(body["active_chapters"].as_array().unwrap().len(), 1);
    assert_eq!(body["active_chapters"][0]["narrative"], "test narrative");
}

#[sqlx::test]
async fn test_seek_eligibility_set_by_reflection_signal_none(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    let chapter_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO lens_chapters (user_id, narrative, duration_days, state) 
         VALUES ($1, 'test', 14, 'active') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    let server = axum_test::TestServer::new(app).unwrap();
    
    let response = server
        .post(&format!("/chapters/{}/reflections", chapter_id))
        .json(&json!({
            "kind": "daily",
            "tested": false,
            "note": "nothing happened",
            "signal": "none"
        }))
        .await;

    response.assert_status_ok();

    let seek_eligible: bool = sqlx::query_scalar(
        "SELECT seek_eligible FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert!(seek_eligible);
}

#[sqlx::test]
async fn test_seek_appears_on_home_when_eligible(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    sqlx::query("UPDATE users SET seek_eligible = true WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let app = through::app::build_router(pool.clone());
    
    let response = axum_test::TestServer::new(app)
        .unwrap()
        .get(&format!("/home?user_id={}", user_id))
        .await;

    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["seek_card"].is_object());
    assert!(body["seek_card"]["id"].is_string());
    assert!(body["seek_card"]["text"].is_string());
}

#[sqlx::test]
async fn test_opening_seek_clears_eligibility(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    sqlx::query("UPDATE users SET seek_eligible = true WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let seek_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO seeks (user_id, text, status) VALUES ($1, 'test seek', 'pending') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    let server = axum_test::TestServer::new(app).unwrap();
    
    let response = server
        .post(&format!("/seek/{}/open", seek_id))
        .await;

    response.assert_status_ok();

    let seek_eligible: bool = sqlx::query_scalar(
        "SELECT seek_eligible FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert!(!seek_eligible);

    let seek_status: String = sqlx::query_scalar(
        "SELECT status FROM seeks WHERE id = $1"
    )
    .bind(seek_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(seek_status, "opened");
}

#[sqlx::test]
async fn test_ignoring_seek_clears_eligibility(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    sqlx::query("UPDATE users SET seek_eligible = true WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let seek_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO seeks (user_id, text, status) VALUES ($1, 'test seek', 'pending') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    let server = axum_test::TestServer::new(app).unwrap();
    
    let response = server
        .post(&format!("/seek/{}/ignore", seek_id))
        .await;

    response.assert_status_ok();

    let seek_eligible: bool = sqlx::query_scalar(
        "SELECT seek_eligible FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert!(!seek_eligible);

    let seek_status: String = sqlx::query_scalar(
        "SELECT status FROM seeks WHERE id = $1"
    )
    .bind(seek_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(seek_status, "ignored");
}

#[sqlx::test]
async fn test_seek_no_longer_appears_after_consumed(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    sqlx::query("UPDATE users SET seek_eligible = true WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await
        .unwrap();

    let seek_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO seeks (user_id, text, status) VALUES ($1, 'test seek', 'pending') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    let server = axum_test::TestServer::new(app).unwrap();
    
    server
        .post(&format!("/seek/{}/open", seek_id))
        .await
        .assert_status_ok();

    let response = server
        .get(&format!("/home?user_id={}", user_id))
        .await;

    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["seek_card"].is_null());
}

#[sqlx::test]
async fn test_past_chapters_endpoint(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    let chapter_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO lens_chapters (user_id, narrative, duration_days, state) 
         VALUES ($1, 'past chapter', 14, 'ended') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    
    let response = axum_test::TestServer::new(app)
        .unwrap()
        .get(&format!("/past-chapters?user_id={}", user_id))
        .await;

    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["narrative"], "past chapter");
}

#[sqlx::test]
async fn test_close_chapter_endpoint(pool: PgPool) {
    let user_id = sqlx::query_scalar::<_, Uuid>("INSERT INTO users DEFAULT VALUES RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    let chapter_id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO lens_chapters (user_id, narrative, duration_days, state) 
         VALUES ($1, 'active chapter', 14, 'active') RETURNING id"
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let app = through::app::build_router(pool.clone());
    let server = axum_test::TestServer::new(app).unwrap();
    
    let response = server
        .post(&format!("/chapters/{}/close", chapter_id))
        .await;

    response.assert_status_ok();

    let state: String = sqlx::query_scalar(
        "SELECT state::text FROM lens_chapters WHERE id = $1"
    )
    .bind(chapter_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(state, "ended");
}
