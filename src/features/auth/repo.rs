use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::db::entities::{Session, User, UserStatus};

use super::error::AuthError;

#[derive(Debug, FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: Uuid,
    token_hash: String,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
    last_seen_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
    revoke_reason: Option<String>,
    ip_address: Option<String>,
    user_agent: Option<String>,
}

impl From<SessionRow> for Session {
    fn from(row: SessionRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            token_hash: row.token_hash,
            created_at: row.created_at,
            expires_at: row.expires_at,
            last_seen_at: row.last_seen_at,
            revoked_at: row.revoked_at,
            revoke_reason: row.revoke_reason,
            ip_address: row.ip_address,
            user_agent: row.user_agent,
        }
    }
}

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
        _ => AuthError::Internal,
    })
}

pub async fn find_user_by_email(db: &PgPool, email: &str) -> Result<Option<User>, AuthError> {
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
        WHERE email = $1
        "#,
    )
    .bind(email)
    .fetch_optional(db)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn find_user_by_id(db: &PgPool, user_id: Uuid) -> Result<Option<User>, AuthError> {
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
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(db)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn update_last_login(db: &PgPool, user_id: Uuid) -> Result<(), AuthError> {
    sqlx::query(
        r#"
        UPDATE users
        SET last_login_at = NOW(), updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .execute(db)
    .await
    .map_err(|_| AuthError::Internal)?;

    Ok(())
}

pub async fn create_session(
    db: &PgPool,
    session_id: Uuid,
    user_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), AuthError> {
    sqlx::query(
        r#"
        INSERT INTO sessions (
            id,
            user_id,
            token_hash,
            expires_at
        )
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(session_id)
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(db)
    .await
    .map_err(|_| AuthError::Internal)?;

    Ok(())
}

pub async fn find_session_by_id(
    db: &PgPool,
    session_id: Uuid,
) -> Result<Option<Session>, AuthError> {
    sqlx::query_as::<_, SessionRow>(
        r#"
        SELECT
            id,
            user_id,
            token_hash,
            created_at,
            expires_at,
            last_seen_at,
            revoked_at,
            revoke_reason,
            ip_address::TEXT AS ip_address,
            user_agent
        FROM sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_optional(db)
    .await
    .map(|row| row.map(Into::into))
    .map_err(|_| AuthError::Internal)
}

pub async fn rotate_session(
    db: &PgPool,
    session_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), AuthError> {
    sqlx::query(
        r#"
        UPDATE sessions
        SET token_hash = $2,
            expires_at = $3,
            last_seen_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(db)
    .await
    .map_err(|_| AuthError::Internal)?;

    Ok(())
}

pub async fn revoke_session(db: &PgPool, session_id: Uuid, reason: &str) -> Result<(), AuthError> {
    sqlx::query(
        r#"
        UPDATE sessions
        SET revoked_at = NOW(), revoke_reason = $2
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .bind(reason)
    .execute(db)
    .await
    .map_err(|_| AuthError::Internal)?;

    Ok(())
}
