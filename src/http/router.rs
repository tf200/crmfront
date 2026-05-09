use axum::{Router, extract::MatchedPath, http::Request, middleware, routing::get};
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultOnFailure, DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::{Level, info_span};

use crate::{
    app::AppState,
    features::{auth, health, users, work_logs},
    http::middleware::{require_admin, require_auth},
};

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::permissive();
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(|request: &Request<_>| {
            let matched_path = request
                .extensions()
                .get::<MatchedPath>()
                .map(MatchedPath::as_str)
                .unwrap_or("<unmatched>");

            info_span!(
                "http_request",
                method = %request.method(),
                matched_path = %matched_path,
                uri = %request.uri(),
            )
        })
        .on_request(DefaultOnRequest::new().level(Level::INFO))
        .on_response(DefaultOnResponse::new().level(Level::INFO))
        .on_failure(DefaultOnFailure::new().level(Level::ERROR));

    let protected_auth_routes = Router::new()
        .route("/me", get(auth::handler::me))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let protected_user_routes = users::handler::router()
        .layer(middleware::from_fn(require_admin))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let protected_work_log_routes = work_logs::handler::router()
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let admin_work_log_routes = work_logs::handler::admin_router()
        .layer(middleware::from_fn(require_admin))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .route("/health", get(health::handler::health_check))
        .nest("/auth", auth::handler::router())
        .nest("/auth", protected_auth_routes)
        .nest("/users", protected_user_routes)
        .nest("/work-logs", protected_work_log_routes)
        .nest("/work-logs/admin", admin_work_log_routes)
        .layer(trace_layer)
        .layer(cors)
        .with_state(state)
}
