use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub app_host: String,
    pub app_port: u16,
    pub jwt_issuer: String,
    pub jwt_access_secret: String,
    pub jwt_refresh_secret: String,
    pub jwt_access_ttl_minutes: i64,
    pub jwt_refresh_ttl_days: i64,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        let database_url = env::var("DATABASE_URL")?;
        let app_host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let app_port = env::var("APP_PORT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(3000);
        let jwt_issuer = env::var("JWT_ISSUER").unwrap_or_else(|_| "crm-backend".to_string());
        let jwt_access_secret = env::var("JWT_ACCESS_SECRET")?;
        let jwt_refresh_secret = env::var("JWT_REFRESH_SECRET")?;
        let jwt_access_ttl_minutes = env::var("JWT_ACCESS_TTL_MINUTES")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(15);
        let jwt_refresh_ttl_days = env::var("JWT_REFRESH_TTL_DAYS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(30);

        Ok(Self {
            database_url,
            app_host,
            app_port,
            jwt_issuer,
            jwt_access_secret,
            jwt_refresh_secret,
            jwt_access_ttl_minutes,
            jwt_refresh_ttl_days,
        })
    }
}
