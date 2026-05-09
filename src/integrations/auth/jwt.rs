use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{config::Config, features::auth::error::AuthError};

const ACCESS_AUDIENCE: &str = "api";
const REFRESH_AUDIENCE: &str = "refresh";
const ACCESS_TOKEN_TYPE: &str = "access";
const REFRESH_TOKEN_TYPE: &str = "refresh";

#[derive(Debug, Clone)]
pub struct JwtService {
    issuer: String,
    access_secret: String,
    refresh_secret: String,
    access_ttl_minutes: i64,
    refresh_ttl_days: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessClaims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
    pub aud: String,
    pub token_type: String,
    pub jti: String,
    pub role_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshClaims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
    pub aud: String,
    pub token_type: String,
    pub jti: String,
    pub session_id: String,
}

#[derive(Debug, Clone)]
pub struct IssuedTokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub refresh_expires_at: DateTime<Utc>,
}

impl JwtService {
    pub fn new(config: &Config) -> Self {
        Self {
            issuer: config.jwt_issuer.clone(),
            access_secret: config.jwt_access_secret.clone(),
            refresh_secret: config.jwt_refresh_secret.clone(),
            access_ttl_minutes: config.jwt_access_ttl_minutes,
            refresh_ttl_days: config.jwt_refresh_ttl_days,
        }
    }

    pub fn issue_token_pair(
        &self,
        user_id: Uuid,
        role_code: &str,
        session_id: Uuid,
    ) -> Result<IssuedTokenPair, AuthError> {
        let now = Utc::now();
        let access_expires_at = now + Duration::minutes(self.access_ttl_minutes);
        let refresh_expires_at = now + Duration::days(self.refresh_ttl_days);

        let access_claims = AccessClaims {
            sub: user_id.to_string(),
            exp: access_expires_at.timestamp() as usize,
            iat: now.timestamp() as usize,
            iss: self.issuer.clone(),
            aud: ACCESS_AUDIENCE.to_string(),
            token_type: ACCESS_TOKEN_TYPE.to_string(),
            jti: Uuid::new_v4().to_string(),
            role_code: role_code.to_string(),
        };

        let refresh_claims = RefreshClaims {
            sub: user_id.to_string(),
            exp: refresh_expires_at.timestamp() as usize,
            iat: now.timestamp() as usize,
            iss: self.issuer.clone(),
            aud: REFRESH_AUDIENCE.to_string(),
            token_type: REFRESH_TOKEN_TYPE.to_string(),
            jti: Uuid::new_v4().to_string(),
            session_id: session_id.to_string(),
        };

        Ok(IssuedTokenPair {
            access_token: encode(
                &self.jwt_header(),
                &access_claims,
                &self.access_encoding_key(),
            )
            .map_err(|_| AuthError::TokenCreation)?,
            refresh_token: encode(
                &self.jwt_header(),
                &refresh_claims,
                &self.refresh_encoding_key(),
            )
            .map_err(|_| AuthError::TokenCreation)?,
            refresh_expires_at,
        })
    }

    pub fn decode_refresh_token(&self, token: &str) -> Result<RefreshClaims, AuthError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&[REFRESH_AUDIENCE]);
        validation.set_required_spec_claims(&["exp", "iat", "iss", "aud", "sub"]);
        validation.leeway = 10;

        let token_data = decode::<RefreshClaims>(token, &self.refresh_decoding_key(), &validation)
            .map_err(|_| AuthError::InvalidToken)?;

        if token_data.claims.token_type != REFRESH_TOKEN_TYPE {
            return Err(AuthError::InvalidToken);
        }

        Ok(token_data.claims)
    }

    pub fn decode_access_token(&self, token: &str) -> Result<AccessClaims, AuthError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&[ACCESS_AUDIENCE]);
        validation.set_required_spec_claims(&["exp", "iat", "iss", "aud", "sub"]);
        validation.leeway = 10;

        let token_data = decode::<AccessClaims>(token, &self.access_decoding_key(), &validation)
            .map_err(|_| AuthError::InvalidToken)?;

        if token_data.claims.token_type != ACCESS_TOKEN_TYPE {
            return Err(AuthError::InvalidToken);
        }

        Ok(token_data.claims)
    }

    pub fn access_expires_in_seconds(&self) -> i64 {
        Duration::minutes(self.access_ttl_minutes).num_seconds()
    }

    pub fn refresh_expires_in_seconds(&self) -> i64 {
        Duration::days(self.refresh_ttl_days).num_seconds()
    }

    fn jwt_header(&self) -> Header {
        let mut header = Header::new(Algorithm::HS256);
        header.typ = Some("JWT".to_string());
        header
    }

    fn access_encoding_key(&self) -> EncodingKey {
        EncodingKey::from_secret(self.access_secret.as_bytes())
    }

    fn access_decoding_key(&self) -> DecodingKey {
        DecodingKey::from_secret(self.access_secret.as_bytes())
    }

    fn refresh_encoding_key(&self) -> EncodingKey {
        EncodingKey::from_secret(self.refresh_secret.as_bytes())
    }

    fn refresh_decoding_key(&self) -> DecodingKey {
        DecodingKey::from_secret(self.refresh_secret.as_bytes())
    }
}
