use argon2::{
    password_hash::{SaltString, rand_core::OsRng},
    Argon2, PasswordHasher,
};
use chrono::{Duration, Local, NaiveTime};
use fake::{
    faker::{
        address::en::{CityName, StreetName},
        company::en::CompanyName,
        name::en::{FirstName, LastName},
    },
    rand::{rngs::StdRng, SeedableRng},
    Fake, RngExt,
};
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::{db::entities::UserStatus, features::auth::error::AuthError};

const DATASET_VERSION: &str = "v1";
const EMPLOYEE_COUNT: usize = 8;
const CUSTOMER_COUNT: usize = 18;
const CONTRACT_COUNT: usize = 22;
const PASSWORD: &str = "Password123!";

#[derive(Debug, Clone, Copy, Default)]
pub struct SeedRandomSummary {
    pub employees_created: usize,
    pub employees_updated: usize,
    pub customers_created: usize,
    pub customers_updated: usize,
    pub contracts_created: usize,
    pub contracts_updated: usize,
    pub work_logs_created: usize,
    pub work_logs_updated: usize,
    pub intervals_inserted: usize,
}

pub async fn seed_random(db: &PgPool) -> Result<SeedRandomSummary, AuthError> {
    let mut tx = db.begin().await.map_err(|_| AuthError::Internal)?;
    let mut summary = SeedRandomSummary::default();

    let employee_ids = seed_employees(&mut tx, &mut summary).await?;
    let customer_ids = seed_customers(&mut tx, &mut summary).await?;
    seed_contracts(&mut tx, &employee_ids, &customer_ids, &mut summary).await?;
    seed_work_logs_for_today(&mut tx, &employee_ids, &mut summary).await?;

    tx.commit().await.map_err(|_| AuthError::Internal)?;
    Ok(summary)
}

async fn seed_employees(
    tx: &mut Transaction<'_, Postgres>,
    summary: &mut SeedRandomSummary,
) -> Result<Vec<Uuid>, AuthError> {
    let mut rng = StdRng::seed_from_u64(11);
    let password_hash = hash_password(PASSWORD)?;
    let mut employee_ids = Vec::with_capacity(EMPLOYEE_COUNT);

    for i in 0..EMPLOYEE_COUNT {
        let id = seed_uuid(&format!("employee:{DATASET_VERSION}:{i}"));
        let email = format!("seed.employee.{i}@example.test");
        let first_name: String = FirstName().fake_with_rng(&mut rng);
        let last_name: String = LastName().fake_with_rng(&mut rng);
        let address = format!(
            "{} {}, {}",
            StreetName().fake_with_rng::<String, _>(&mut rng),
            rng.random_range(1..180),
            CityName().fake_with_rng::<String, _>(&mut rng)
        );
        let phone = format!("+3161{:07}", rng.random_range(0..10_000_000));

        let row = sqlx::query(
            r#"
            INSERT INTO users (
                id,
                email,
                password_hash,
                first_name,
                last_name,
                address,
                phone_number,
                role_code,
                status
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, 'employee', $8)
            ON CONFLICT (email) DO UPDATE
            SET
                first_name = EXCLUDED.first_name,
                last_name = EXCLUDED.last_name,
                address = EXCLUDED.address,
                phone_number = EXCLUDED.phone_number,
                role_code = EXCLUDED.role_code,
                status = EXCLUDED.status,
                updated_at = NOW()
            RETURNING id, xmax = 0 AS inserted
            "#,
        )
        .bind(id)
        .bind(&email)
        .bind(&password_hash)
        .bind(&first_name)
        .bind(&last_name)
        .bind(&address)
        .bind(&phone)
        .bind(UserStatus::Active)
        .fetch_one(tx.as_mut())
        .await
        .map_err(|_| AuthError::Internal)?;

        employee_ids.push(row.try_get("id").map_err(|_| AuthError::Internal)?);

        if row.try_get("inserted").map_err(|_| AuthError::Internal)? {
            summary.employees_created += 1;
        } else {
            summary.employees_updated += 1;
        }
    }

    Ok(employee_ids)
}

async fn seed_customers(
    tx: &mut Transaction<'_, Postgres>,
    summary: &mut SeedRandomSummary,
) -> Result<Vec<Uuid>, AuthError> {
    let mut rng = StdRng::seed_from_u64(22);
    let mut customer_ids = Vec::with_capacity(CUSTOMER_COUNT);

    for i in 0..CUSTOMER_COUNT {
        let id = seed_uuid(&format!("customer:{DATASET_VERSION}:{i}"));
        let bsn = format!("{:09}", 900_000_000_u32 + i as u32);
        let full_name = format!(
            "{} {}",
            FirstName().fake_with_rng::<String, _>(&mut rng),
            LastName().fake_with_rng::<String, _>(&mut rng)
        );
        let phone = format!("+3162{:07}", rng.random_range(0..10_000_000));
        let email = format!("seed.customer.{i}@example.test");
        let address = format!(
            "{} {}, {}",
            StreetName().fake_with_rng::<String, _>(&mut rng),
            rng.random_range(1..180),
            CityName().fake_with_rng::<String, _>(&mut rng)
        );
        let notes = Some(format!("Seeded customer {}", i + 1));

        let row = sqlx::query(
            r#"
            INSERT INTO customers (id, bsn, full_name, phone_number, email, address, notes)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (bsn) DO UPDATE
            SET
                full_name = EXCLUDED.full_name,
                phone_number = EXCLUDED.phone_number,
                email = EXCLUDED.email,
                address = EXCLUDED.address,
                notes = EXCLUDED.notes,
                updated_at = NOW()
            RETURNING id, xmax = 0 AS inserted
            "#,
        )
        .bind(id)
        .bind(&bsn)
        .bind(&full_name)
        .bind(&phone)
        .bind(&email)
        .bind(&address)
        .bind(notes)
        .fetch_one(tx.as_mut())
        .await
        .map_err(|_| AuthError::Internal)?;

        customer_ids.push(row.try_get("id").map_err(|_| AuthError::Internal)?);

        if row.try_get("inserted").map_err(|_| AuthError::Internal)? {
            summary.customers_created += 1;
        } else {
            summary.customers_updated += 1;
        }
    }

    Ok(customer_ids)
}

async fn seed_contracts(
    tx: &mut Transaction<'_, Postgres>,
    employee_ids: &[Uuid],
    customer_ids: &[Uuid],
    summary: &mut SeedRandomSummary,
) -> Result<(), AuthError> {
    let mut rng = StdRng::seed_from_u64(33);
    let today = Local::now().date_naive();

    for i in 0..CONTRACT_COUNT {
        let id = seed_uuid(&format!("contract:{DATASET_VERSION}:{i}"));
        let provider_name: String = CompanyName().fake_with_rng(&mut rng);
        let plan_name = format!("Plan {}", rng.random_range(100..999));
        let customer_id = customer_ids[(i * 3) % customer_ids.len()];
        let sold_by_user_id = employee_ids[i % employee_ids.len()];
        let sold_date = today - Duration::days((i % 30) as i64);
        let sold_time = NaiveTime::from_hms_opt(9 + (i % 8) as u32, if i % 2 == 0 { 0 } else { 30 }, 0)
            .ok_or(AuthError::Internal)?;
        let sold_at = sold_date.and_time(sold_time).and_utc();
        let notes = Some(format!("Seeded contract {}", i + 1));

        let row = sqlx::query(
            r#"
            INSERT INTO contracts (
                id,
                customer_id,
                sold_by_user_id,
                sold_at,
                provider_name,
                plan_name,
                notes
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (id) DO UPDATE
            SET
                customer_id = EXCLUDED.customer_id,
                sold_by_user_id = EXCLUDED.sold_by_user_id,
                sold_at = EXCLUDED.sold_at,
                provider_name = EXCLUDED.provider_name,
                plan_name = EXCLUDED.plan_name,
                notes = EXCLUDED.notes,
                updated_at = NOW()
            RETURNING xmax = 0 AS inserted
            "#,
        )
        .bind(id)
        .bind(customer_id)
        .bind(sold_by_user_id)
        .bind(sold_at)
        .bind(&provider_name)
        .bind(&plan_name)
        .bind(notes)
        .fetch_one(tx.as_mut())
        .await
        .map_err(|_| AuthError::Internal)?;

        if row.try_get("inserted").map_err(|_| AuthError::Internal)? {
            summary.contracts_created += 1;
        } else {
            summary.contracts_updated += 1;
        }
    }

    Ok(())
}

async fn seed_work_logs_for_today(
    tx: &mut Transaction<'_, Postgres>,
    employee_ids: &[Uuid],
    summary: &mut SeedRandomSummary,
) -> Result<(), AuthError> {
    let today = Local::now().date_naive();

    for (i, employee_id) in employee_ids.iter().copied().enumerate() {
        let id = seed_uuid(&format!("work-log:{DATASET_VERSION}:{today}:{i}"));
        let notes = Some(format!("Seeded shift for {}", today));

        let row = sqlx::query(
            r#"
            INSERT INTO work_logs (id, employee_id, work_date, notes)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (id) DO UPDATE
            SET
                employee_id = EXCLUDED.employee_id,
                work_date = EXCLUDED.work_date,
                notes = EXCLUDED.notes,
                updated_at = NOW()
            RETURNING xmax = 0 AS inserted
            "#,
        )
        .bind(id)
        .bind(employee_id)
        .bind(today)
        .bind(notes)
        .fetch_one(tx.as_mut())
        .await
        .map_err(|_| AuthError::Internal)?;

        if row.try_get("inserted").map_err(|_| AuthError::Internal)? {
            summary.work_logs_created += 1;
        } else {
            summary.work_logs_updated += 1;
        }

        sqlx::query("DELETE FROM work_log_intervals WHERE work_log_id = $1")
            .bind(id)
            .execute(tx.as_mut())
            .await
            .map_err(|_| AuthError::Internal)?;

        for slot in 0..interval_specs(i) {
            let interval_id = seed_uuid(&format!("work-log-interval:{DATASET_VERSION}:{today}:{i}:{slot}"));
            let (start_time, end_time) = interval_times(slot)?;

            sqlx::query(
                "INSERT INTO work_log_intervals (id, work_log_id, start_time, end_time) VALUES ($1, $2, $3, $4)",
            )
            .bind(interval_id)
            .bind(id)
            .bind(start_time)
            .bind(end_time)
            .execute(tx.as_mut())
            .await
            .map_err(|_| AuthError::Internal)?;

            summary.intervals_inserted += 1;
        }
    }

    Ok(())
}

fn interval_specs(employee_index: usize) -> usize {
    if employee_index % 3 == 0 { 1 } else { 2 }
}

fn interval_times(slot: usize) -> Result<(NaiveTime, NaiveTime), AuthError> {
    let start_hour = 9 + (slot as u32 * 4);
    let start_time = NaiveTime::from_hms_opt(start_hour, 0, 0).ok_or(AuthError::Internal)?;
    let end_time = NaiveTime::from_hms_opt(start_hour + 3, 0, 0).ok_or(AuthError::Internal)?;
    Ok((start_time, end_time))
}

fn seed_uuid(key: &str) -> Uuid {
    Uuid::new_v5(&Uuid::NAMESPACE_OID, key.as_bytes())
}

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);

    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|password_hash| password_hash.to_string())
        .map_err(|_| AuthError::PasswordHash)
}
