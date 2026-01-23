use axum_test::TestServer;
use axum_test::http::{HeaderName, HeaderValue};
use serde_json::json;

async fn setup_test_server() -> TestServer {
    dotenvy::dotenv().ok();
    
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for tests");
    
    let db = through::db::connect(&database_url)
        .await
        .expect("Failed to connect to test database");
    
    let app = through::app::build_router(db);
    TestServer::new(app).expect("Failed to create test server")
}

#[tokio::test]
async fn test_signup_creates_user() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    let response = server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await;
    
    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["access_token"].is_string());
    assert!(body["refresh_token"].is_string());
    assert_eq!(body["user"]["email"].as_str().unwrap(), email);
}

#[tokio::test]
async fn test_signup_rejects_duplicate_email() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await
        .assert_status_ok();
    
    let response = server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password456"
        }))
        .await;
    
    response.assert_status_bad_request();
}

#[tokio::test]
async fn test_signup_validates_email() {
    let server = setup_test_server().await;
    
    let response = server
        .post("/auth/signup")
        .json(&json!({
            "email": "not-an-email",
            "password": "password123"
        }))
        .await;
    
    response.assert_status_bad_request();
}

#[tokio::test]
async fn test_signup_validates_password_length() {
    let server = setup_test_server().await;
    
    let response = server
        .post("/auth/signup")
        .json(&json!({
            "email": "test@example.com",
            "password": "short"
        }))
        .await;
    
    response.assert_status_bad_request();
}

#[tokio::test]
async fn test_login_returns_tokens() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    let password = "password123";
    
    server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": password
        }))
        .await
        .assert_status_ok();
    
    let response = server
        .post("/auth/login")
        .json(&json!({
            "email": email,
            "password": password
        }))
        .await;
    
    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["access_token"].is_string());
    assert!(body["refresh_token"].is_string());
    assert_eq!(body["user"]["email"].as_str().unwrap(), email);
}

#[tokio::test]
async fn test_login_rejects_invalid_credentials() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await
        .assert_status_ok();
    
    let response = server
        .post("/auth/login")
        .json(&json!({
            "email": email,
            "password": "wrongpassword"
        }))
        .await;
    
    response.assert_status_unauthorized();
}

#[tokio::test]
async fn test_login_rejects_nonexistent_user() {
    let server = setup_test_server().await;
    
    let response = server
        .post("/auth/login")
        .json(&json!({
            "email": "nonexistent@example.com",
            "password": "password123"
        }))
        .await;
    
    response.assert_status_unauthorized();
}

#[tokio::test]
async fn test_me_endpoint_returns_user() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    let signup_response = server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await;
    
    let signup_body: serde_json::Value = signup_response.json();
    let access_token = signup_body["access_token"].as_str().unwrap();
    
    let response = server
        .get("/auth/me")
        .add_header(
            HeaderName::from_static("authorization"),
            HeaderValue::from_str(&format!("Bearer {}", access_token)).unwrap()
        )
        .await;
    
    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert_eq!(body["email"].as_str().unwrap(), email);
}

#[tokio::test]
async fn test_me_endpoint_rejects_missing_token() {
    let server = setup_test_server().await;
    
    let response = server
        .get("/auth/me")
        .await;
    
    response.assert_status_unauthorized();
}

#[tokio::test]
async fn test_me_endpoint_rejects_invalid_token() {
    let server = setup_test_server().await;
    
    let response = server
        .get("/auth/me")
        .add_header(
            HeaderName::from_static("authorization"),
            HeaderValue::from_static("Bearer invalid_token")
        )
        .await;
    
    response.assert_status_unauthorized();
}

#[tokio::test]
async fn test_refresh_token_returns_new_access_token() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    let signup_response = server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await;
    
    let signup_body: serde_json::Value = signup_response.json();
    let refresh_token = signup_body["refresh_token"].as_str().unwrap();
    
    let response = server
        .post("/auth/refresh")
        .json(&json!({
            "refresh_token": refresh_token
        }))
        .await;
    
    response.assert_status_ok();
    
    let body: serde_json::Value = response.json();
    assert!(body["access_token"].is_string());
}

#[tokio::test]
async fn test_logout_revokes_refresh_token() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    let signup_response = server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await;
    
    let signup_body: serde_json::Value = signup_response.json();
    let access_token = signup_body["access_token"].as_str().unwrap();
    let refresh_token = signup_body["refresh_token"].as_str().unwrap();
    
    let logout_response = server
        .post("/auth/logout")
        .add_header(
            HeaderName::from_static("authorization"),
            HeaderValue::from_str(&format!("Bearer {}", access_token)).unwrap()
        )
        .json(&json!({
            "refresh_token": refresh_token
        }))
        .await;
    
    logout_response.assert_status_ok();
    
    let refresh_response = server
        .post("/auth/refresh")
        .json(&json!({
            "refresh_token": refresh_token
        }))
        .await;
    
    refresh_response.assert_status_unauthorized();
}

#[tokio::test]
async fn test_protected_endpoint_requires_auth() {
    let server = setup_test_server().await;
    
    let response = server
        .get("/home")
        .await;
    
    response.assert_status_unauthorized();
}

#[tokio::test]
async fn test_protected_endpoint_works_with_valid_token() {
    let server = setup_test_server().await;
    
    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());
    
    let signup_response = server
        .post("/auth/signup")
        .json(&json!({
            "email": email,
            "password": "password123"
        }))
        .await;
    
    let signup_body: serde_json::Value = signup_response.json();
    let access_token = signup_body["access_token"].as_str().unwrap();
    
    let response = server
        .get("/home")
        .add_header(
            HeaderName::from_static("authorization"),
            HeaderValue::from_str(&format!("Bearer {}", access_token)).unwrap()
        )
        .await;
    
    response.assert_status_ok();
}
