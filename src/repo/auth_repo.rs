use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

pub struct RefreshSession {
    pub id: Uuid,
    pub user_id: Uuid,
    pub refresh_token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

pub async fn create_user_with_credentials(
    db: &PgPool,
    email: &str,
    password_hash: &str,
) -> AppResult<AuthUser> {
    tracing::info!(email, "Creating user with credentials");
    
    let row: (Uuid, String, String, DateTime<Utc>) = sqlx::query_as(
        r#"
        INSERT INTO users (email, password_hash)
        VALUES ($1, $2)
        RETURNING id, email, password_hash, created_at
        "#
    )
    .bind(email)
    .bind(password_hash)
    .fetch_one(db)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db_err) = &e {
            if db_err.is_unique_violation() {
                tracing::warn!(email, "email already exists");
                return AppError::BadRequest("email already exists".into());
            }
        }
        tracing::error!(error = %e, "failed to create user");
        AppError::Db(e)
    })?;

    tracing::info!(user_id = %row.0, email, "User created successfully");
    
    Ok(AuthUser {
        id: row.0,
        email: row.1,
        password_hash: row.2,
        created_at: row.3,
    })
}

pub async fn get_user_by_email(db: &PgPool, email: &str) -> AppResult<Option<AuthUser>> {
    tracing::debug!(email, "Fetching user by email");
    
    let row: Option<(Uuid, String, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, email, password_hash, created_at FROM users WHERE email = $1"
    )
    .bind(email)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, email, password_hash, created_at)| AuthUser {
        id,
        email,
        password_hash,
        created_at,
    }))
}

pub async fn get_user_by_id(db: &PgPool, user_id: Uuid) -> AppResult<Option<AuthUser>> {
    tracing::debug!(user_id = %user_id, "Fetching user by id");
    
    let row: Option<(Uuid, String, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, email, password_hash, created_at FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, email, password_hash, created_at)| AuthUser {
        id,
        email,
        password_hash,
        created_at,
    }))
}

pub async fn create_refresh_session(
    db: &PgPool,
    user_id: Uuid,
    refresh_token_hash: &str,
    expires_at: DateTime<Utc>,
) -> AppResult<Uuid> {
    tracing::debug!(user_id = %user_id, "Creating refresh session");
    
    let session_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO refresh_sessions (user_id, refresh_token_hash, expires_at)
        VALUES ($1, $2, $3)
        RETURNING id
        "#
    )
    .bind(user_id)
    .bind(refresh_token_hash)
    .bind(expires_at)
    .fetch_one(db)
    .await?;

    tracing::info!(session_id = %session_id, user_id = %user_id, "Refresh session created");
    Ok(session_id)
}

pub async fn get_refresh_session(
    db: &PgPool,
    refresh_token_hash: &str,
) -> AppResult<Option<RefreshSession>> {
    tracing::debug!("Fetching refresh session");
    
    let row: Option<(Uuid, Uuid, String, DateTime<Utc>, DateTime<Utc>, Option<DateTime<Utc>>)> = sqlx::query_as(
        r#"
        SELECT id, user_id, refresh_token_hash, created_at, expires_at, revoked_at
        FROM refresh_sessions
        WHERE refresh_token_hash = $1
        "#
    )
    .bind(refresh_token_hash)
    .fetch_optional(db)
    .await?;

    Ok(row.map(|(id, user_id, refresh_token_hash, created_at, expires_at, revoked_at)| {
        RefreshSession {
            id,
            user_id,
            refresh_token_hash,
            created_at,
            expires_at,
            revoked_at,
        }
    }))
}

pub async fn revoke_refresh_session(db: &PgPool, session_id: Uuid) -> AppResult<()> {
    tracing::info!(session_id = %session_id, "Revoking refresh session");
    
    sqlx::query(
        "UPDATE refresh_sessions SET revoked_at = now() WHERE id = $1"
    )
    .bind(session_id)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn revoke_all_user_sessions(db: &PgPool, user_id: Uuid) -> AppResult<()> {
    tracing::info!(user_id = %user_id, "Revoking all user sessions");
    
    sqlx::query(
        "UPDATE refresh_sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL"
    )
    .bind(user_id)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn cleanup_expired_sessions(db: &PgPool) -> AppResult<u64> {
    let result = sqlx::query(
        "DELETE FROM refresh_sessions WHERE expires_at < now()"
    )
    .execute(db)
    .await?;

    Ok(result.rows_affected())
}
