use crate::integrations::auth::jwt::JwtService;

use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt: JwtService,
}

impl AppState {
    pub fn new(db: PgPool, jwt: JwtService) -> Self {
        Self { db, jwt }
    }
}
