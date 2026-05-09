use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, patch},
};
use uuid::Uuid;
use validator::Validate;

use crate::{app::AppState, features::auth::error::AuthError};

use super::{
    dto::{
        CreateUserInput, CreateUserResponse, ListUsersQuery, ListUsersResponse, UpdateUserInput,
        UpdateUserResponse,
    },
    service,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users).post(create_user))
        .route("/{user_id}", patch(update_user))
}

pub async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListUsersQuery>,
) -> Result<(StatusCode, Json<ListUsersResponse>), AuthError> {
    query.validate()?;

    let users = service::list_users(&state, query).await?;

    Ok((StatusCode::OK, Json(users)))
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(input): Json<CreateUserInput>,
) -> Result<(StatusCode, Json<CreateUserResponse>), AuthError> {
    input.validate()?;

    let user = service::create_user(&state, input).await?;

    Ok((StatusCode::CREATED, Json(user.into())))
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    Json(input): Json<UpdateUserInput>,
) -> Result<(StatusCode, Json<UpdateUserResponse>), AuthError> {
    input.validate()?;

    let user = service::update_user(&state, user_id, input).await?;

    Ok((StatusCode::OK, Json(user)))
}
