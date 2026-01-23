use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
}

impl Claims {
    pub fn user_id(&self) -> AppResult<Uuid> {
        Uuid::parse_str(&self.sub)
            .map_err(|_| AppError::Unauthorized("invalid user id in token".into()))
    }
}

pub struct JwtConfig {
    pub secret: String,
    pub access_token_expiry_secs: i64,
    pub refresh_token_expiry_secs: i64,
}

impl JwtConfig {
    pub fn from_env() -> AppResult<Self> {
        let secret = std::env::var("JWT_SECRET")
            .map_err(|_| AppError::Internal("JWT_SECRET not set".into()))?;
        
        if secret.len() < 32 {
            return Err(AppError::Internal("JWT_SECRET must be at least 32 characters".into()));
        }
        
        let access_token_expiry_secs = std::env::var("JWT_ACCESS_TOKEN_EXPIRY_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3600);
        
        let refresh_token_expiry_secs = std::env::var("JWT_REFRESH_TOKEN_EXPIRY_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(2592000);
        
        Ok(Self {
            secret,
            access_token_expiry_secs,
            refresh_token_expiry_secs,
        })
    }
}

pub fn create_access_token(user_id: Uuid, config: &JwtConfig) -> AppResult<String> {
    let now = Utc::now();
    let exp = now + Duration::seconds(config.access_token_expiry_secs);
    
    let claims = Claims {
        sub: user_id.to_string(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("failed to create token: {}", e)))
}

pub fn create_refresh_token(user_id: Uuid, config: &JwtConfig) -> AppResult<String> {
    let now = Utc::now();
    let exp = now + Duration::seconds(config.refresh_token_expiry_secs);
    
    let claims = Claims {
        sub: user_id.to_string(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("failed to create refresh token: {}", e)))
}

pub fn verify_token(token: &str, config: &JwtConfig) -> AppResult<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| {
        tracing::debug!("token verification failed: {}", e);
        AppError::Unauthorized("invalid or expired token".into())
    })?;
    
    Ok(token_data.claims)
}
