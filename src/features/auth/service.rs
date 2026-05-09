use argon2::{
    Argon2, PasswordHasher, PasswordVerifier,
    password_hash::{PasswordHash, SaltString, rand_core::OsRng},
};
use chrono::Utc;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::app::AppState;
use crate::db::entities::{User, UserStatus};

use super::{
    dto::{
        AuthTokenResponse, LoginInput, LogoutInput, RefreshTokenInput, RegisterUserInput,
        UserResponse,
    },
    error::AuthError,
    repo,
};

const DEFAULT_ROLE_CODE: &str = "employee";

pub async fn register_user(state: &AppState, input: RegisterUserInput) -> Result<User, AuthError> {
    let email = input.email.trim().to_lowercase();
    let first_name = input.first_name.trim().to_string();
    let last_name = input.last_name.trim().to_string();
    let address = input
        .address
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let phone_number = input
        .phone_number
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);

    let password_hash = hash_password(&input.password)?;

    repo::create_user(
        &state.db,
        &email,
        &password_hash,
        &first_name,
        &last_name,
        address.as_deref(),
        phone_number.as_deref(),
        DEFAULT_ROLE_CODE,
        UserStatus::Active,
    )
    .await
}

pub async fn login_user(
    state: &AppState,
    input: LoginInput,
) -> Result<AuthTokenResponse, AuthError> {
    let email = input.email.trim().to_lowercase();
    let user = repo::find_user_by_email(&state.db, &email)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    ensure_active_user(&user)?;
    verify_password(&input.password, &user.password_hash)?;

    let session_id = Uuid::new_v4();
    let tokens = state
        .jwt
        .issue_token_pair(user.id, &user.role_code, session_id)?;
    let refresh_token_hash = hash_token(&tokens.refresh_token);

    repo::create_session(
        &state.db,
        session_id,
        user.id,
        &refresh_token_hash,
        tokens.refresh_expires_at,
    )
    .await?;
    repo::update_last_login(&state.db, user.id).await?;

    Ok(AuthTokenResponse {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        token_type: "Bearer",
        access_expires_in: state.jwt.access_expires_in_seconds(),
        refresh_expires_in: state.jwt.refresh_expires_in_seconds(),
        user: UserResponse::from(user),
    })
}

pub async fn refresh_tokens(
    state: &AppState,
    input: RefreshTokenInput,
) -> Result<AuthTokenResponse, AuthError> {
    let refresh_token = input.refresh_token.trim();
    let claims = state.jwt.decode_refresh_token(refresh_token)?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidToken)?;
    let session_id = Uuid::parse_str(&claims.session_id).map_err(|_| AuthError::InvalidToken)?;
    let session = repo::find_session_by_id(&state.db, session_id)
        .await?
        .ok_or(AuthError::InvalidToken)?;

    if session.user_id != user_id
        || session.revoked_at.is_some()
        || session.expires_at <= Utc::now()
    {
        return Err(AuthError::InvalidToken);
    }

    let presented_hash = hash_token(refresh_token);

    if session.token_hash != presented_hash {
        repo::revoke_session(&state.db, session.id, "refresh token reuse detected").await?;
        return Err(AuthError::InvalidToken);
    }

    let user = repo::find_user_by_id(&state.db, user_id)
        .await?
        .ok_or(AuthError::InvalidToken)?;

    ensure_active_user(&user)?;

    let tokens = state
        .jwt
        .issue_token_pair(user.id, &user.role_code, session.id)?;
    let refresh_token_hash = hash_token(&tokens.refresh_token);

    repo::rotate_session(
        &state.db,
        session.id,
        &refresh_token_hash,
        tokens.refresh_expires_at,
    )
    .await?;

    Ok(AuthTokenResponse {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        token_type: "Bearer",
        access_expires_in: state.jwt.access_expires_in_seconds(),
        refresh_expires_in: state.jwt.refresh_expires_in_seconds(),
        user: UserResponse::from(user),
    })
}

pub async fn get_current_user(state: &AppState, user_id: Uuid) -> Result<User, AuthError> {
    let user = repo::find_user_by_id(&state.db, user_id)
        .await?
        .ok_or(AuthError::InvalidToken)?;

    ensure_active_user(&user)?;

    Ok(user)
}

pub async fn logout_user(state: &AppState, input: LogoutInput) -> Result<(), AuthError> {
    let refresh_token = input.refresh_token.trim();
    let claims = state.jwt.decode_refresh_token(refresh_token)?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidToken)?;
    let session_id = Uuid::parse_str(&claims.session_id).map_err(|_| AuthError::InvalidToken)?;
    let session = repo::find_session_by_id(&state.db, session_id)
        .await?
        .ok_or(AuthError::InvalidToken)?;

    if session.user_id != user_id || session.revoked_at.is_some() {
        return Err(AuthError::InvalidToken);
    }

    let presented_hash = hash_token(refresh_token);

    if session.token_hash != presented_hash {
        repo::revoke_session(&state.db, session.id, "refresh token mismatch on logout").await?;
        return Err(AuthError::InvalidToken);
    }

    repo::revoke_session(&state.db, session.id, "user logout").await
}

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);

    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|password_hash| password_hash.to_string())
        .map_err(|_| AuthError::PasswordHash)
}

fn verify_password(password: &str, password_hash: &str) -> Result<(), AuthError> {
    let parsed_hash = PasswordHash::new(password_hash).map_err(|_| AuthError::PasswordVerify)?;

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|_| AuthError::InvalidCredentials)
}

fn ensure_active_user(user: &User) -> Result<(), AuthError> {
    if user.status != UserStatus::Active {
        return Err(AuthError::InactiveUser);
    }

    Ok(())
}

fn hash_token(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}
