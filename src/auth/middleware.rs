use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use crate::error::AppError;

use super::jwt::{verify_token, JwtConfig};

pub struct AuthUser {
    pub user_id: Uuid,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| {
                tracing::debug!("missing authorization header");
                AppError::Unauthorized("missing authorization header".into()).into_response()
            })?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| {
                tracing::debug!("invalid authorization header format");
                AppError::Unauthorized("invalid authorization header format".into()).into_response()
            })?;

        let config = JwtConfig::from_env().map_err(|e| {
            tracing::error!("failed to load JWT config: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "authentication configuration error").into_response()
        })?;

        let claims = verify_token(token, &config).map_err(|e| {
            tracing::debug!("token verification failed: {}", e);
            e.into_response()
        })?;

        let user_id = claims.user_id().map_err(|e| {
            tracing::debug!("invalid user_id in token: {}", e);
            e.into_response()
        })?;

        tracing::debug!(user_id = %user_id, "authenticated request");

        Ok(AuthUser { user_id })
    }
}
