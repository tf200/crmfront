use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::{
    app::AppState,
    db::entities::{User, UserStatus},
    features::auth::{self, dto::UserResponse, error::AuthError},
    http::pagination::PaginatedResponse,
};

use uuid::Uuid;

use super::dto::{CreateUserInput, ListUsersQuery, UpdateUserInput};
use super::repo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedAdminInput {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedEmployeeInput {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
}

pub async fn create_user(state: &AppState, input: CreateUserInput) -> Result<User, AuthError> {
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
    let role_code = input.role_code.trim().to_lowercase();
    let password_hash = hash_password(&input.password)?;

    repo::create_user(
        &state.db,
        &email,
        &password_hash,
        &first_name,
        &last_name,
        address.as_deref(),
        phone_number.as_deref(),
        &role_code,
        UserStatus::Active,
    )
    .await
}

pub async fn seed_admin(db: &PgPool, input: SeedAdminInput) -> Result<bool, AuthError> {
    let email = input.email.trim().to_lowercase();

    if email.is_empty() {
        return Err(AuthError::Validation("seed admin email is required".into()));
    }

    if input.password.len() < 8 {
        return Err(AuthError::Validation(
            "seed admin password must be at least 8 characters".into(),
        ));
    }

    if auth::repo::find_user_by_email(db, &email)
        .await?
        .is_some()
    {
        return Ok(false);
    }

    let first_name = input.first_name.trim();
    let last_name = input.last_name.trim();

    if first_name.is_empty() || last_name.is_empty() {
        return Err(AuthError::Validation(
            "seed admin first_name and last_name are required".into(),
        ));
    }

    let password_hash = hash_password(&input.password)?;

    auth::repo::create_user(
        db,
        &email,
        &password_hash,
        first_name,
        last_name,
        None,
        None,
        "admin",
        UserStatus::Active,
    )
    .await?;

    Ok(true)
}

pub async fn seed_employee(db: &PgPool, input: SeedEmployeeInput) -> Result<bool, AuthError> {
    let email = input.email.trim().to_lowercase();

    if email.is_empty() {
        return Err(AuthError::Validation(
            "seed employee email is required".into(),
        ));
    }

    if input.password.len() < 8 {
        return Err(AuthError::Validation(
            "seed employee password must be at least 8 characters".into(),
        ));
    }

    if auth::repo::find_user_by_email(db, &email)
        .await?
        .is_some()
    {
        return Ok(false);
    }

    let first_name = input.first_name.trim();
    let last_name = input.last_name.trim();

    if first_name.is_empty() || last_name.is_empty() {
        return Err(AuthError::Validation(
            "seed employee first_name and last_name are required".into(),
        ));
    }

    let password_hash = hash_password(&input.password)?;

    auth::repo::create_user(
        db,
        &email,
        &password_hash,
        first_name,
        last_name,
        None,
        None,
        "employee",
        UserStatus::Active,
    )
    .await?;

    Ok(true)
}

pub async fn list_users(
    state: &AppState,
    query: ListUsersQuery,
) -> Result<PaginatedResponse<UserResponse>, AuthError> {
    let search = query.normalized_search();
    let items = repo::list_users(
        &state.db,
        search.as_deref(),
        query.page.limit(),
        query.page.offset(),
    )
    .await?;
    let total = repo::count_users(&state.db, search.as_deref()).await?;

    Ok(PaginatedResponse::new(
        items.into_iter().map(UserResponse::from).collect(),
        query.page.page,
        query.page.per_page,
        total,
    ))
}

pub async fn update_user(
    state: &AppState,
    user_id: Uuid,
    input: UpdateUserInput,
) -> Result<UserResponse, AuthError> {
    let user = repo::update_user(
        &state.db,
        user_id,
        input.normalized_first_name().as_deref(),
        input.normalized_last_name().as_deref(),
        input.normalized_address().as_deref(),
        input.normalized_phone_number().as_deref(),
        input.normalized_role_code().as_deref(),
        input.status,
    )
    .await?
    .ok_or(AuthError::UserNotFound)?;

    Ok(UserResponse::from(user))
}

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);

    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|password_hash| password_hash.to_string())
        .map_err(|_| AuthError::PasswordHash)
}
