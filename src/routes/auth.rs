use axum::{extract::State, routing::{get, post}, Json, Router};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use validator::Validate;

use crate::{
    auth::{
        jwt::{create_access_token, create_refresh_token, verify_token, JwtConfig},
        middleware::AuthUser,
        password::{hash_password, hash_refresh_token, verify_password},
    },
    error::{AppError, AppResult},
    repo::auth_repo,
};

#[derive(Clone)]
pub struct AuthState {
    pub db: PgPool,
}

pub fn router(db: PgPool) -> Router {
    Router::new()
        .route("/auth/signup", post(signup))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
        .with_state(AuthState { db })
}

#[derive(Debug, Deserialize, Validate)]
struct SignupReq {
    #[validate(email)]
    email: String,
    #[validate(length(min = 8, message = "password must be at least 8 characters"))]
    password: String,
}

#[derive(Debug, Serialize)]
struct AuthResp {
    access_token: String,
    refresh_token: String,
    user: UserResp,
}

#[derive(Debug, Serialize)]
struct UserResp {
    id: String,
    email: String,
    created_at: String,
}

async fn signup(
    State(st): State<AuthState>,
    Json(req): Json<SignupReq>,
) -> AppResult<Json<AuthResp>> {
    tracing::info!(email = %req.email, "POST /auth/signup - User signup");
    
    req.validate()
        .map_err(|e| AppError::BadRequest(format!("validation error: {}", e)))?;
    
    let password_hash = hash_password(&req.password)?;
    
    let user = auth_repo::create_user_with_credentials(&st.db, &req.email, &password_hash).await?;
    
    let jwt_config = JwtConfig::from_env()?;
    let access_token = create_access_token(user.id, &jwt_config)?;
    let refresh_token = create_refresh_token(user.id, &jwt_config)?;
    
    let refresh_token_hash = hash_refresh_token(&refresh_token);
    let expires_at = Utc::now() + Duration::seconds(jwt_config.refresh_token_expiry_secs);
    
    auth_repo::create_refresh_session(&st.db, user.id, &refresh_token_hash, expires_at).await?;
    
    tracing::info!(user_id = %user.id, email = %user.email, "User signed up successfully");
    
    Ok(Json(AuthResp {
        access_token,
        refresh_token,
        user: UserResp {
            id: user.id.to_string(),
            email: user.email,
            created_at: user.created_at.to_rfc3339(),
        },
    }))
}

#[derive(Debug, Deserialize, Validate)]
struct LoginReq {
    #[validate(email)]
    email: String,
    password: String,
}

async fn login(
    State(st): State<AuthState>,
    Json(req): Json<LoginReq>,
) -> AppResult<Json<AuthResp>> {
    tracing::info!(email = %req.email, "POST /auth/login - User login");
    
    req.validate()
        .map_err(|e| AppError::BadRequest(format!("validation error: {}", e)))?;
    
    let user = auth_repo::get_user_by_email(&st.db, &req.email)
        .await?
        .ok_or_else(|| {
            tracing::warn!(email = %req.email, "login failed: user not found");
            AppError::Unauthorized("invalid credentials".into())
        })?;
    
    let password_valid = verify_password(&req.password, &user.password_hash)?;
    
    if !password_valid {
        tracing::warn!(email = %req.email, user_id = %user.id, "login failed: invalid password");
        return Err(AppError::Unauthorized("invalid credentials".into()));
    }
    
    let jwt_config = JwtConfig::from_env()?;
    let access_token = create_access_token(user.id, &jwt_config)?;
    let refresh_token = create_refresh_token(user.id, &jwt_config)?;
    
    let refresh_token_hash = hash_refresh_token(&refresh_token);
    let expires_at = Utc::now() + Duration::seconds(jwt_config.refresh_token_expiry_secs);
    
    auth_repo::create_refresh_session(&st.db, user.id, &refresh_token_hash, expires_at).await?;
    
    tracing::info!(user_id = %user.id, email = %user.email, "User logged in successfully");
    
    Ok(Json(AuthResp {
        access_token,
        refresh_token,
        user: UserResp {
            id: user.id.to_string(),
            email: user.email,
            created_at: user.created_at.to_rfc3339(),
        },
    }))
}

#[derive(Debug, Deserialize)]
struct RefreshReq {
    refresh_token: String,
}

#[derive(Debug, Serialize)]
struct RefreshResp {
    access_token: String,
}

async fn refresh(
    State(st): State<AuthState>,
    Json(req): Json<RefreshReq>,
) -> AppResult<Json<RefreshResp>> {
    tracing::info!("POST /auth/refresh - Refreshing access token");
    
    let jwt_config = JwtConfig::from_env()?;
    let claims = verify_token(&req.refresh_token, &jwt_config)?;
    let user_id = claims.user_id()?;
    
    let refresh_token_hash = hash_refresh_token(&req.refresh_token);
    
    let session = auth_repo::get_refresh_session(&st.db, &refresh_token_hash)
        .await?
        .ok_or_else(|| {
            tracing::warn!("refresh failed: session not found");
            AppError::Unauthorized("invalid refresh token".into())
        })?;
    
    if session.user_id != user_id {
        tracing::warn!(session_user = %session.user_id, token_user = %user_id, "refresh failed: user mismatch");
        return Err(AppError::Unauthorized("invalid refresh token".into()));
    }
    
    if session.revoked_at.is_some() {
        tracing::warn!(session_id = %session.id, "refresh failed: session revoked");
        return Err(AppError::Unauthorized("refresh token revoked".into()));
    }
    
    if session.expires_at < Utc::now() {
        tracing::warn!(session_id = %session.id, "refresh failed: session expired");
        return Err(AppError::Unauthorized("refresh token expired".into()));
    }
    
    let access_token = create_access_token(user_id, &jwt_config)?;
    
    tracing::info!(user_id = %user_id, "Access token refreshed successfully");
    
    Ok(Json(RefreshResp { access_token }))
}

async fn logout(
    State(st): State<AuthState>,
    auth_user: AuthUser,
    Json(req): Json<RefreshReq>,
) -> AppResult<Json<serde_json::Value>> {
    tracing::info!(user_id = %auth_user.user_id, "POST /auth/logout - User logout");
    
    let refresh_token_hash = hash_refresh_token(&req.refresh_token);
    
    if let Some(session) = auth_repo::get_refresh_session(&st.db, &refresh_token_hash).await? {
        if session.user_id == auth_user.user_id {
            auth_repo::revoke_refresh_session(&st.db, session.id).await?;
            tracing::info!(user_id = %auth_user.user_id, session_id = %session.id, "User logged out successfully");
        }
    }
    
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn me(
    State(st): State<AuthState>,
    auth_user: AuthUser,
) -> AppResult<Json<UserResp>> {
    tracing::debug!(user_id = %auth_user.user_id, "GET /auth/me - Get current user");
    
    let user = auth_repo::get_user_by_id(&st.db, auth_user.user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    
    Ok(Json(UserResp {
        id: user.id.to_string(),
        email: user.email,
        created_at: user.created_at.to_rfc3339(),
    }))
}
