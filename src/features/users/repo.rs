use sqlx::PgPool;

use crate::{
    db::entities::{User, UserStatus},
    features::auth::error::AuthError,
};

pub async fn create_user(
    db: &PgPool,
    email: &str,
    password_hash: &str,
    first_name: &str,
    last_name: &str,
    address: Option<&str>,
    phone_number: Option<&str>,
    role_code: &str,
    status: UserStatus,
) -> Result<User, AuthError> {
    sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (
            email,
            password_hash,
            first_name,
            last_name,
            address,
            phone_number,
            role_code,
            status
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING
            id,
            email,
            password_hash,
            first_name,
            last_name,
            address,
            phone_number,
            role_code,
            status,
            email_verified_at,
            password_changed_at,
            last_login_at,
            created_at,
            updated_at
        "#,
    )
    .bind(email)
    .bind(password_hash)
    .bind(first_name)
    .bind(last_name)
    .bind(address)
    .bind(phone_number)
    .bind(role_code)
    .bind(status)
    .fetch_one(db)
    .await
    .map_err(|error| match error {
        sqlx::Error::Database(db_error) if db_error.code().as_deref() == Some("23505") => {
            AuthError::EmailAlreadyInUse
        }
        sqlx::Error::Database(db_error) if db_error.code().as_deref() == Some("23503") => {
            AuthError::InvalidRole
        }
        _ => AuthError::Internal,
    })
}

pub async fn list_users(
    db: &PgPool,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<User>, AuthError> {
    let search_pattern = search.map(|value| format!("%{value}%"));

    sqlx::query_as::<_, User>(
        r#"
        SELECT
            id,
            email,
            password_hash,
            first_name,
            last_name,
            address,
            phone_number,
            role_code,
            status,
            email_verified_at,
            password_changed_at,
            last_login_at,
            created_at,
            updated_at
        FROM users
        WHERE (
            $1::TEXT IS NULL
            OR first_name ILIKE $1
            OR last_name ILIKE $1
            OR CONCAT(first_name, ' ', last_name) ILIKE $1
        )
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(search_pattern)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn count_users(db: &PgPool, search: Option<&str>) -> Result<i64, AuthError> {
    let search_pattern = search.map(|value| format!("%{value}%"));

    sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM users
        WHERE (
            $1::TEXT IS NULL
            OR first_name ILIKE $1
            OR last_name ILIKE $1
            OR CONCAT(first_name, ' ', last_name) ILIKE $1
        )
        "#,
    )
    .bind(search_pattern)
    .fetch_one(db)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn update_user(
    db: &PgPool,
    user_id: uuid::Uuid,
    first_name: Option<&str>,
    last_name: Option<&str>,
    address: Option<&str>,
    phone_number: Option<&str>,
    role_code: Option<&str>,
    status: Option<UserStatus>,
) -> Result<Option<User>, AuthError> {
    sqlx::query_as::<_, User>(
        r#"
        UPDATE users
        SET first_name = COALESCE($2, first_name),
            last_name = COALESCE($3, last_name),
            address = COALESCE($4, address),
            phone_number = COALESCE($5, phone_number),
            role_code = COALESCE($6, role_code),
            status = COALESCE($7, status),
            updated_at = NOW()
        WHERE id = $1
        RETURNING
            id,
            email,
            password_hash,
            first_name,
            last_name,
            address,
            phone_number,
            role_code,
            status,
            email_verified_at,
            password_changed_at,
            last_login_at,
            created_at,
            updated_at
        "#,
    )
    .bind(user_id)
    .bind(first_name)
    .bind(last_name)
    .bind(address)
    .bind(phone_number)
    .bind(role_code)
    .bind(status)
    .fetch_optional(db)
    .await
    .map_err(|error| match error {
        sqlx::Error::Database(db_error) if db_error.code().as_deref() == Some("23503") => {
            AuthError::InvalidRole
        }
        _ => AuthError::Internal,
    })
}
