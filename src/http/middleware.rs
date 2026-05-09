use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{
    app::AppState,
    features::auth::{error::AuthError, repo},
};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub role_code: String,
}

pub async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AuthError> {
    let bearer_token = extract_bearer_token(
        request
            .headers()
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok()),
    )?;

    let claims = state.jwt.decode_access_token(bearer_token)?;
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidToken)?;
    let user = repo::find_user_by_id(&state.db, user_id)
        .await?
        .ok_or(AuthError::InvalidToken)?;

    request.extensions_mut().insert(AuthenticatedUser {
        user_id: user.id,
        role_code: user.role_code,
    });

    Ok(next.run(request).await)
}

#[allow(dead_code)]
pub async fn enforce_roles(
    request: Request,
    next: Next,
    allowed_roles: &'static [&'static str],
) -> Result<Response, AuthError> {
    let authenticated_user = request
        .extensions()
        .get::<AuthenticatedUser>()
        .ok_or(AuthError::Internal)?;

    if !allowed_roles
        .iter()
        .any(|role| authenticated_user.role_code == *role)
    {
        return Err(AuthError::Forbidden);
    }

    Ok(next.run(request).await)
}

pub async fn require_admin(request: Request, next: Next) -> Result<Response, AuthError> {
    enforce_roles(request, next, &["admin"]).await
}

fn extract_bearer_token(header_value: Option<&str>) -> Result<&str, AuthError> {
    let header_value = header_value.ok_or(AuthError::MissingAuthHeader)?;
    let (scheme, token) = header_value
        .split_once(' ')
        .ok_or(AuthError::InvalidToken)?;

    if !scheme.eq_ignore_ascii_case("bearer") || token.trim().is_empty() {
        return Err(AuthError::InvalidToken);
    }

    Ok(token.trim())
}
