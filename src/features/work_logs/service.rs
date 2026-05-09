use std::collections::HashMap;

use chrono::{Days, NaiveDate};

use crate::{app::AppState, features::auth::error::AuthError};

use super::{
    dto::{
        AdminWorkLogResponse, ContractCustomerResponse, ContractSaleResponse, CreateWorkLogInput,
        DailyEmployeeEntriesResponse, EmployeeDailyEntryResponse, MyDailyWorkLogsResponse,
        WorkLogIntervalResponse, WorkLogResponse,
    },
    repo,
};

pub async fn create_work_log(
    state: &AppState,
    employee_id: uuid::Uuid,
    input: CreateWorkLogInput,
) -> Result<WorkLogResponse, AuthError> {
    validate_create_work_log_input(&input)?;

    let mut tx = state.db.begin().await.map_err(|_| AuthError::Internal)?;
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let work_log = repo::create_work_log(&mut tx, employee_id, input.work_date, notes).await?;
    let start_times: Vec<_> = input
        .intervals
        .iter()
        .map(|interval| interval.start_time)
        .collect();
    let end_times: Vec<_> = input
        .intervals
        .iter()
        .map(|interval| interval.end_time)
        .collect();
    let created_intervals =
        repo::create_work_log_intervals(&mut tx, work_log.id, &start_times, &end_times).await?;

    tx.commit().await.map_err(|_| AuthError::Internal)?;

    Ok(WorkLogResponse::from_parts(work_log, created_intervals))
}

pub async fn list_daily_employee_entries(
    state: &AppState,
    day: NaiveDate,
    search: Option<String>,
) -> Result<DailyEmployeeEntriesResponse, AuthError> {
    let employees = repo::list_employee_daily_entries(&state.db, search.as_deref()).await?;
    let work_logs = repo::list_work_logs_for_day(&state.db, day).await?;
    let sold_from = day
        .and_hms_opt(0, 0, 0)
        .ok_or(AuthError::Internal)?
        .and_utc();
    let sold_until = day
        .checked_add_days(Days::new(1))
        .ok_or(AuthError::Internal)?
        .and_hms_opt(0, 0, 0)
        .ok_or(AuthError::Internal)?
        .and_utc();
    let contract_sales =
        repo::list_contract_sales_for_range(&state.db, sold_from, sold_until).await?;

    let mut items: Vec<EmployeeDailyEntryResponse> = employees
        .into_iter()
        .map(|employee| EmployeeDailyEntryResponse {
            employee_id: employee.employee_id,
            first_name: employee.first_name,
            last_name: employee.last_name,
            work_logs: Vec::new(),
            sold_contracts: Vec::new(),
        })
        .collect();
    let employee_index: HashMap<uuid::Uuid, usize> = items
        .iter()
        .enumerate()
        .map(|(index, item)| (item.employee_id, index))
        .collect();
    let mut work_log_index: HashMap<uuid::Uuid, (usize, usize)> = HashMap::new();

    for row in work_logs {
        let Some(&item_index) = employee_index.get(&row.employee_id) else {
            continue;
        };

        let log_position = if let Some(&(existing_item_index, existing_log_index)) =
            work_log_index.get(&row.work_log_id)
        {
            if existing_item_index == item_index {
                existing_log_index
            } else {
                continue;
            }
        } else {
            let logs = &mut items[item_index].work_logs;
            logs.push(AdminWorkLogResponse {
                id: row.work_log_id,
                work_date: row.work_date,
                notes: row.notes,
                intervals: Vec::new(),
                created_at: row.work_log_created_at,
                updated_at: row.work_log_updated_at,
            });
            let new_index = logs.len() - 1;
            work_log_index.insert(row.work_log_id, (item_index, new_index));
            new_index
        };

        if let (Some(interval_id), Some(start_time), Some(end_time), Some(created_at)) = (
            row.interval_id,
            row.interval_start_time,
            row.interval_end_time,
            row.interval_created_at,
        ) {
            items[item_index].work_logs[log_position]
                .intervals
                .push(WorkLogIntervalResponse {
                    id: interval_id,
                    start_time,
                    end_time,
                    created_at,
                });
        }
    }

    for sale in contract_sales {
        let Some(&item_index) = employee_index.get(&sale.employee_id) else {
            continue;
        };

        items[item_index].sold_contracts.push(ContractSaleResponse {
            id: sale.contract_id,
            sold_at: sale.sold_at,
            provider_name: sale.provider_name,
            plan_name: sale.plan_name,
            notes: sale.notes,
            customer: ContractCustomerResponse {
                id: sale.customer_id,
                bsn: sale.customer_bsn,
                full_name: sale.customer_full_name,
                phone_number: sale.customer_phone_number,
                email: sale.customer_email,
            },
        });
    }

    items.retain(|item| !item.work_logs.is_empty() || !item.sold_contracts.is_empty());

    Ok(DailyEmployeeEntriesResponse { day, items })
}

pub async fn list_my_daily_work_logs(
    state: &AppState,
    employee_id: uuid::Uuid,
    day: NaiveDate,
) -> Result<MyDailyWorkLogsResponse, AuthError> {
    let rows = repo::list_work_logs_for_day_and_employee(&state.db, day, employee_id).await?;

    let mut work_logs_map: HashMap<uuid::Uuid, (AdminWorkLogResponse, Vec<WorkLogIntervalResponse>)> = HashMap::new();

    for row in rows {
        let entry = work_logs_map.entry(row.work_log_id).or_insert_with(|| {
            (
                AdminWorkLogResponse {
                    id: row.work_log_id,
                    work_date: row.work_date,
                    notes: row.notes,
                    intervals: Vec::new(),
                    created_at: row.work_log_created_at,
                    updated_at: row.work_log_updated_at,
                },
                Vec::new(),
            )
        });

        if let (Some(interval_id), Some(start_time), Some(end_time), Some(created_at)) = (
            row.interval_id,
            row.interval_start_time,
            row.interval_end_time,
            row.interval_created_at,
        ) {
            entry.1.push(WorkLogIntervalResponse {
                id: interval_id,
                start_time,
                end_time,
                created_at,
            });
        }
    }

    let work_logs: Vec<WorkLogResponse> = work_logs_map
        .into_iter()
        .map(|(_id, (mut wl, intervals))| {
            wl.intervals = intervals;
            WorkLogResponse {
                id: wl.id,
                employee_id,
                work_date: wl.work_date,
                notes: wl.notes,
                intervals: wl.intervals,
                created_at: wl.created_at,
                updated_at: wl.updated_at,
            }
        })
        .collect();

    Ok(MyDailyWorkLogsResponse { day, work_logs })
}

fn validate_create_work_log_input(input: &CreateWorkLogInput) -> Result<(), AuthError> {
    if input.intervals.is_empty() {
        return Err(AuthError::Validation(
            "intervals: at least one interval is required".into(),
        ));
    }

    let mut sorted_intervals: Vec<&super::dto::CreateWorkLogIntervalInput> =
        input.intervals.iter().collect();
    sorted_intervals.sort_by_key(|interval| interval.start_time);

    for interval in &sorted_intervals {
        if interval.end_time <= interval.start_time {
            return Err(AuthError::Validation(
                "intervals: each interval must end after it starts".into(),
            ));
        }
    }

    for pair in sorted_intervals.windows(2) {
        let current = pair[0];
        let next = pair[1];

        if current.end_time > next.start_time {
            return Err(AuthError::Validation(
                "intervals: work intervals cannot overlap".into(),
            ));
        }
    }

    Ok(())
}
