use axum::{
    Extension, Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::{get, post},
};

use crate::{app::AppState, features::auth::error::AuthError, http::middleware::AuthenticatedUser};

use super::{
    dto::{
        CreateWorkLogInput, DailyEmployeeEntriesResponse, ListDailyEmployeeEntriesQuery,
        ListMyDailyWorkLogsQuery, MyDailyWorkLogsResponse, WorkLogResponse,
    },
    service,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(create_work_log))
        .route("/my-daily", get(list_my_daily_work_logs))
        .route("/my-daily/", get(list_my_daily_work_logs))
}

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/daily", get(list_daily_employee_entries))
        .route("/daily/", get(list_daily_employee_entries))
}

pub async fn create_work_log(
    State(state): State<AppState>,
    Extension(authenticated_user): Extension<AuthenticatedUser>,
    Json(input): Json<CreateWorkLogInput>,
) -> Result<(StatusCode, Json<WorkLogResponse>), AuthError> {
    let work_log = service::create_work_log(&state, authenticated_user.user_id, input).await?;

    Ok((StatusCode::CREATED, Json(work_log)))
}

pub async fn list_daily_employee_entries(
    State(state): State<AppState>,
    Query(query): Query<ListDailyEmployeeEntriesQuery>,
) -> Result<(StatusCode, Json<DailyEmployeeEntriesResponse>), AuthError> {
    let entries =
        service::list_daily_employee_entries(&state, query.day, query.normalized_search()).await?;

    Ok((StatusCode::OK, Json(entries)))
}

pub async fn list_my_daily_work_logs(
    State(state): State<AppState>,
    Extension(authenticated_user): Extension<AuthenticatedUser>,
    Query(query): Query<ListMyDailyWorkLogsQuery>,
) -> Result<Json<MyDailyWorkLogsResponse>, AuthError> {
    let work_logs = service::list_my_daily_work_logs(
        &state,
        authenticated_user.user_id,
        query.day,
    )
    .await?;

    Ok(Json(work_logs))
}
