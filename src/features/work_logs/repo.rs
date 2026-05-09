use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::db::entities::{WorkLog, WorkLogInterval};
use crate::features::auth::error::AuthError;

#[derive(Debug, FromRow)]
pub struct EmployeeDailyEntryRow {
    pub employee_id: Uuid,
    pub first_name: String,
    pub last_name: String,
}

#[derive(Debug, FromRow)]
pub struct WorkLogWithIntervalRow {
    pub employee_id: Uuid,
    pub work_log_id: Uuid,
    pub work_date: NaiveDate,
    pub notes: Option<String>,
    pub work_log_created_at: DateTime<Utc>,
    pub work_log_updated_at: DateTime<Utc>,
    pub interval_id: Option<Uuid>,
    pub interval_start_time: Option<NaiveTime>,
    pub interval_end_time: Option<NaiveTime>,
    pub interval_created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
pub struct ContractSaleRow {
    pub employee_id: Uuid,
    pub contract_id: Uuid,
    pub sold_at: DateTime<Utc>,
    pub provider_name: Option<String>,
    pub plan_name: Option<String>,
    pub notes: Option<String>,
    pub customer_id: Uuid,
    pub customer_bsn: String,
    pub customer_full_name: String,
    pub customer_phone_number: Option<String>,
    pub customer_email: Option<String>,
}

pub async fn create_work_log(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    work_date: chrono::NaiveDate,
    notes: Option<&str>,
) -> Result<WorkLog, AuthError> {
    sqlx::query_as::<_, WorkLog>(
        r#"
        INSERT INTO work_logs (employee_id, work_date, notes)
        VALUES ($1, $2, $3)
        RETURNING id, employee_id, work_date, notes, created_at, updated_at
        "#,
    )
    .bind(employee_id)
    .bind(work_date)
    .bind(notes)
    .fetch_one(tx.as_mut())
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn create_work_log_intervals(
    tx: &mut Transaction<'_, Postgres>,
    work_log_id: Uuid,
    start_times: &[NaiveTime],
    end_times: &[NaiveTime],
) -> Result<Vec<WorkLogInterval>, AuthError> {
    sqlx::query_as::<_, WorkLogInterval>(
        r#"
        INSERT INTO work_log_intervals (work_log_id, start_time, end_time)
        SELECT
            $1,
            start_time,
            end_time
        FROM UNNEST($2::TIME[], $3::TIME[]) AS interval_rows(start_time, end_time)
        RETURNING id, work_log_id, start_time, end_time, created_at
        "#,
    )
    .bind(work_log_id)
    .bind(start_times)
    .bind(end_times)
    .fetch_all(tx.as_mut())
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn list_employee_daily_entries(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<EmployeeDailyEntryRow>, AuthError> {
    sqlx::query_as::<_, EmployeeDailyEntryRow>(
        r#"
        SELECT
            id AS employee_id,
            first_name,
            last_name
        FROM users
        WHERE role_code = 'employee'
          AND (
              $1::TEXT IS NULL
              OR first_name ILIKE '%' || $1 || '%'
              OR last_name ILIKE '%' || $1 || '%'
          )
        ORDER BY first_name, last_name, id
        "#,
    )
    .bind(search)
    .fetch_all(pool)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn list_work_logs_for_day(
    pool: &PgPool,
    day: NaiveDate,
) -> Result<Vec<WorkLogWithIntervalRow>, AuthError> {
    sqlx::query_as::<_, WorkLogWithIntervalRow>(
        r#"
        SELECT
            wl.employee_id,
            wl.id AS work_log_id,
            wl.work_date,
            wl.notes,
            wl.created_at AS work_log_created_at,
            wl.updated_at AS work_log_updated_at,
            wli.id AS interval_id,
            wli.start_time AS interval_start_time,
            wli.end_time AS interval_end_time,
            wli.created_at AS interval_created_at
        FROM work_logs wl
        LEFT JOIN work_log_intervals wli ON wli.work_log_id = wl.id
        WHERE wl.work_date = $1
        ORDER BY wl.employee_id, wl.created_at, wli.start_time, wli.id
        "#,
    )
    .bind(day)
    .fetch_all(pool)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn list_work_logs_for_day_and_employee(
    pool: &PgPool,
    day: NaiveDate,
    employee_id: Uuid,
) -> Result<Vec<WorkLogWithIntervalRow>, AuthError> {
    sqlx::query_as::<_, WorkLogWithIntervalRow>(
        r#"
        SELECT
            wl.employee_id,
            wl.id AS work_log_id,
            wl.work_date,
            wl.notes,
            wl.created_at AS work_log_created_at,
            wl.updated_at AS work_log_updated_at,
            wli.id AS interval_id,
            wli.start_time AS interval_start_time,
            wli.end_time AS interval_end_time,
            wli.created_at AS interval_created_at
        FROM work_logs wl
        LEFT JOIN work_log_intervals wli ON wli.work_log_id = wl.id
        WHERE wl.work_date = $1 AND wl.employee_id = $2
        ORDER BY wl.employee_id, wl.created_at, wli.start_time, wli.id
        "#,
    )
    .bind(day)
    .bind(employee_id)
    .fetch_all(pool)
    .await
    .map_err(|_| AuthError::Internal)
}

pub async fn list_contract_sales_for_range(
    pool: &PgPool,
    sold_from: DateTime<Utc>,
    sold_until: DateTime<Utc>,
) -> Result<Vec<ContractSaleRow>, AuthError> {
    sqlx::query_as::<_, ContractSaleRow>(
        r#"
        SELECT
            c.sold_by_user_id AS employee_id,
            c.id AS contract_id,
            c.sold_at,
            c.provider_name,
            c.plan_name,
            c.notes,
            cu.id AS customer_id,
            cu.bsn AS customer_bsn,
            cu.full_name AS customer_full_name,
            cu.phone_number AS customer_phone_number,
            cu.email::TEXT AS customer_email
        FROM contracts c
        INNER JOIN customers cu ON cu.id = c.customer_id
        WHERE c.sold_at >= $1 AND c.sold_at < $2
        ORDER BY c.sold_by_user_id, c.sold_at, c.id
        "#,
    )
    .bind(sold_from)
    .bind(sold_until)
    .fetch_all(pool)
    .await
    .map_err(|_| AuthError::Internal)
}
