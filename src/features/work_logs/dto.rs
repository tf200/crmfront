use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::entities::{WorkLog, WorkLogInterval};

#[derive(Debug, Clone, Deserialize)]
pub struct ListMyDailyWorkLogsQuery {
    pub day: NaiveDate,
}

#[derive(Debug, Clone, Serialize)]
pub struct MyDailyWorkLogsResponse {
    pub day: NaiveDate,
    pub work_logs: Vec<WorkLogResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateWorkLogInput {
    pub work_date: NaiveDate,
    pub notes: Option<String>,
    pub intervals: Vec<CreateWorkLogIntervalInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateWorkLogIntervalInput {
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListDailyEmployeeEntriesQuery {
    pub day: NaiveDate,
    pub search: Option<String>,
}

impl ListDailyEmployeeEntriesQuery {
    pub fn normalized_search(&self) -> Option<String> {
        self.search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkLogResponse {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub work_date: NaiveDate,
    pub notes: Option<String>,
    pub intervals: Vec<WorkLogIntervalResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkLogIntervalResponse {
    pub id: Uuid,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyEmployeeEntriesResponse {
    pub day: NaiveDate,
    pub items: Vec<EmployeeDailyEntryResponse>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EmployeeDailyEntryResponse {
    pub employee_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub work_logs: Vec<AdminWorkLogResponse>,
    pub sold_contracts: Vec<ContractSaleResponse>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminWorkLogResponse {
    pub id: Uuid,
    pub work_date: NaiveDate,
    pub notes: Option<String>,
    pub intervals: Vec<WorkLogIntervalResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContractSaleResponse {
    pub id: Uuid,
    pub sold_at: DateTime<Utc>,
    pub provider_name: Option<String>,
    pub plan_name: Option<String>,
    pub notes: Option<String>,
    pub customer: ContractCustomerResponse,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContractCustomerResponse {
    pub id: Uuid,
    pub bsn: String,
    pub full_name: String,
    pub phone_number: Option<String>,
    pub email: Option<String>,
}

impl WorkLogResponse {
    pub fn from_parts(work_log: WorkLog, intervals: Vec<WorkLogInterval>) -> Self {
        Self {
            id: work_log.id,
            employee_id: work_log.employee_id,
            work_date: work_log.work_date,
            notes: work_log.notes,
            intervals: intervals
                .into_iter()
                .map(WorkLogIntervalResponse::from)
                .collect(),
            created_at: work_log.created_at,
            updated_at: work_log.updated_at,
        }
    }
}

impl From<WorkLogInterval> for WorkLogIntervalResponse {
    fn from(interval: WorkLogInterval) -> Self {
        Self {
            id: interval.id,
            start_time: interval.start_time,
            end_time: interval.end_time,
            created_at: interval.created_at,
        }
    }
}
