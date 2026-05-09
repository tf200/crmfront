mod app;
mod config;
mod db;
mod features;
mod http;
mod integrations;

use std::{env, io};

use axum::serve;
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use app::AppState;
use config::Config;
use features::users::service::SeedAdminInput;
use features::users::service::SeedEmployeeInput;
use integrations::auth::jwt::JwtService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    init_tracing();

    let command = env::args().nth(1);
    let config = Config::from_env()?;
    let pool = db::create_pool(&config).await?;

    db::run_migrations(&pool).await?;

    match command.as_deref() {
        None | Some("serve") => {
            let jwt = JwtService::new(&config);
            let state = AppState::new(pool, jwt);
            let app = http::router::create_router(state);
            let address = format!("{}:{}", config.app_host, config.app_port);
            let listener = TcpListener::bind(&address).await?;

            info!(address = %address, "server listening");

            serve(listener, app).await?;
        }
        Some("seed-admin") => {
            let seed_input = load_seed_admin_input()?;
            let created = features::users::service::seed_admin(&pool, seed_input).await?;

            if created {
                info!("admin user seeded successfully");
            } else {
                info!("admin user already exists; skipping seed");
            }
        }
        Some("seed-employee") => {
            let seed_input = load_seed_employee_input()?;
            let created = features::users::service::seed_employee(&pool, seed_input).await?;

            if created {
                info!("employee user seeded successfully");
            } else {
                info!("employee user already exists; skipping seed");
            }
        }
        Some("seed-random") => {
            let summary = features::seed::service::seed_random(&pool).await?;
            info!(
                employees_created = summary.employees_created,
                employees_updated = summary.employees_updated,
                customers_created = summary.customers_created,
                customers_updated = summary.customers_updated,
                contracts_created = summary.contracts_created,
                contracts_updated = summary.contracts_updated,
                work_logs_created = summary.work_logs_created,
                work_logs_updated = summary.work_logs_updated,
                intervals_inserted = summary.intervals_inserted,
                "random seed completed"
            );
        }
        Some(other) => {
            warn!(command = %other, "unknown command received");
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "unknown command: {other}. expected `serve`, `seed-admin`, or `seed-random`"
                ),
            )
            .into());
        }
    }

    Ok(())
}

fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("crm_backend=info,tower_http=info"));
    let log_format = env::var("LOG_FORMAT").unwrap_or_else(|_| "pretty".to_string());

    match log_format.as_str() {
        "json" => tracing_subscriber::fmt()
            .with_env_filter(env_filter)
            .with_target(false)
            .json()
            .init(),
        _ => tracing_subscriber::fmt()
            .with_env_filter(env_filter)
            .with_target(false)
            .compact()
            .init(),
    }
}

fn load_seed_admin_input() -> Result<SeedAdminInput, io::Error> {
    Ok(SeedAdminInput {
        email: required_env("SEED_ADMIN_EMAIL")?,
        password: required_env("SEED_ADMIN_PASSWORD")?,
        first_name: env::var("SEED_ADMIN_FIRST_NAME").unwrap_or_else(|_| "System".to_string()),
        last_name: env::var("SEED_ADMIN_LAST_NAME").unwrap_or_else(|_| "Admin".to_string()),
    })
}

fn load_seed_employee_input() -> Result<SeedEmployeeInput, io::Error> {
    Ok(SeedEmployeeInput {
        email: required_env("SEED_EMPLOYEE_EMAIL")?,
        password: required_env("SEED_EMPLOYEE_PASSWORD")?,
        first_name: required_env("SEED_EMPLOYEE_FIRST_NAME")?,
        last_name: required_env("SEED_EMPLOYEE_LAST_NAME")?,
    })
}

fn required_env(name: &str) -> Result<String, io::Error> {
    env::var(name).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("missing required environment variable: {name}"),
        )
    })
}
