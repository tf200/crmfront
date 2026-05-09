use axum::{Extension, Json, Router, extract::State, http::StatusCode, routing::post};
use validator::Validate;

use crate::{app::AppState, http::middleware::AuthenticatedUser};

use super::{
    dto::{
        AuthTokenResponse, LoginInput, LogoutInput, RefreshTokenInput, RegisterUserInput,
        UserResponse,
    },
    error::AuthError,
    service,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
}

pub async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterUserInput>,
) -> Result<(StatusCode, Json<UserResponse>), AuthError> {
    input.validate()?;

    let user = service::register_user(&state, input).await?;

    Ok((StatusCode::CREATED, Json(user.into())))
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<(StatusCode, Json<AuthTokenResponse>), AuthError> {
    input.validate()?;

    let tokens = service::login_user(&state, input).await?;

    Ok((StatusCode::OK, Json(tokens)))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(input): Json<RefreshTokenInput>,
) -> Result<(StatusCode, Json<AuthTokenResponse>), AuthError> {
    input.validate()?;

    let tokens = service::refresh_tokens(&state, input).await?;

    Ok((StatusCode::OK, Json(tokens)))
}

pub async fn logout(
    State(state): State<AppState>,
    Json(input): Json<LogoutInput>,
) -> Result<StatusCode, AuthError> {
    input.validate()?;

    service::logout_user(&state, input).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn me(
    State(state): State<AppState>,
    Extension(authenticated_user): Extension<AuthenticatedUser>,
) -> Result<(StatusCode, Json<UserResponse>), AuthError> {
    let user = service::get_current_user(&state, authenticated_user.user_id).await?;

    Ok((StatusCode::OK, Json(user.into())))
}
