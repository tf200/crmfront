use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("email is already in use")]
    EmailAlreadyInUse,
    #[error("user not found")]
    UserNotFound,
    #[error("missing authorization header")]
    MissingAuthHeader,
    #[allow(dead_code)]
    #[error("forbidden")]
    Forbidden,
    #[error("invalid role")]
    InvalidRole,
    #[error("invalid credentials")]
    InvalidCredentials,
    #[error("account is not active")]
    InactiveUser,
    #[error("invalid or expired token")]
    InvalidToken,
    #[error("failed to create token")]
    TokenCreation,
    #[error("{0}")]
    Validation(String),
    #[error("failed to hash password")]
    PasswordHash,
    #[error("failed to verify password")]
    PasswordVerify,
    #[error("internal server error")]
    Internal,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::EmailAlreadyInUse => StatusCode::CONFLICT,
            Self::UserNotFound => StatusCode::NOT_FOUND,
            Self::MissingAuthHeader | Self::InvalidCredentials | Self::InvalidToken => {
                StatusCode::UNAUTHORIZED
            }
            Self::Forbidden | Self::InactiveUser => StatusCode::FORBIDDEN,
            Self::Validation(_) | Self::InvalidRole => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PasswordHash | Self::PasswordVerify | Self::TokenCreation | Self::Internal => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        let body = Json(ErrorResponse {
            error: self.to_string(),
        });

        (status, body).into_response()
    }
}

impl From<ValidationErrors> for AuthError {
    fn from(errors: ValidationErrors) -> Self {
        Self::Validation(errors.to_string())
    }
}
