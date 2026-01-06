#[cfg(not(target_arch = "wasm32"))]
use crate::db;
use crate::models::{Category, DailySummary, TimeEntry};
#[cfg(not(target_arch = "wasm32"))]
use chrono::{Local, Utc};
use dioxus::prelude::*;

#[server]
pub async fn start_timer(category: Category) -> Result<TimeEntry, ServerFnError> {
    let start_time = Utc::now().to_rfc3339();
    let id = db::insert_entry(category, &start_time)
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(TimeEntry {
        id,
        category,
        start_time,
        end_time: None,
        duration_seconds: None,
    })
}

#[server]
pub async fn stop_timer(id: i64, start_time: String) -> Result<TimeEntry, ServerFnError> {
    let start = chrono::DateTime::parse_from_rfc3339(&start_time)
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    let end = Utc::now();
    let duration_seconds = (end - start.with_timezone(&Utc)).num_seconds();
    let end_time = end.to_rfc3339();

    db::stop_entry(id, &end_time, duration_seconds)
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(TimeEntry {
        id,
        category: Category::Sales, // Will be overwritten by actual data
        start_time,
        end_time: Some(end_time),
        duration_seconds: Some(duration_seconds),
    })
}

#[server]
pub async fn get_active_timer() -> Result<Option<TimeEntry>, ServerFnError> {
    db::get_active_entry().map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn get_today_summary() -> Result<DailySummary, ServerFnError> {
    let today = Local::now().format("%Y-%m-%d").to_string();
    db::get_daily_summary(&today).map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn get_entries() -> Result<Vec<TimeEntry>, ServerFnError> {
    db::get_all_entries().map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn delete_entry(id: i64) -> Result<(), ServerFnError> {
    db::delete_entry(id).map_err(|e| ServerFnError::new(e.to_string()))
}

#[server]
pub async fn create_manual_entry(
    category: Category,
    date: String,
    start_time: String,
    end_time: String,
) -> Result<TimeEntry, ServerFnError> {
    use chrono::NaiveTime;
    use chrono_tz::Europe::Copenhagen;

    let date = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .map_err(|e| ServerFnError::new(format!("Invalid date: {}", e)))?;

    let start = NaiveTime::parse_from_str(&start_time, "%H:%M")
        .map_err(|e| ServerFnError::new(format!("Invalid start time: {}", e)))?;

    let end = NaiveTime::parse_from_str(&end_time, "%H:%M")
        .map_err(|e| ServerFnError::new(format!("Invalid end time: {}", e)))?;

    if end <= start {
        return Err(ServerFnError::new("End time must be after start time"));
    }

    let start_dt = date
        .and_time(start)
        .and_local_timezone(Copenhagen)
        .single()
        .ok_or_else(|| ServerFnError::new("Invalid start datetime"))?;

    let end_dt = date
        .and_time(end)
        .and_local_timezone(Copenhagen)
        .single()
        .ok_or_else(|| ServerFnError::new("Invalid end datetime"))?;

    let duration_seconds = (end_dt - start_dt).num_seconds();
    let start_rfc = start_dt.to_rfc3339();
    let end_rfc = end_dt.to_rfc3339();

    let id = db::insert_manual_entry(category, &start_rfc, &end_rfc, duration_seconds)
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(TimeEntry {
        id,
        category,
        start_time: start_rfc,
        end_time: Some(end_rfc),
        duration_seconds: Some(duration_seconds),
    })
}
