use crate::models::{Category, DailySummary, TimeEntry};
use rusqlite::{Connection, Result};
use std::path::PathBuf;

fn get_db_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(home).join(".time-registration");
    std::fs::create_dir_all(&dir).ok();
    dir.join("data.db")
}

pub fn get_connection() -> Result<Connection> {
    let path = get_db_path();
    let conn = Connection::open(path)?;
    init_db(&conn)?;
    Ok(conn)
}

fn init_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS time_entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            category TEXT NOT NULL,
            start_time TEXT NOT NULL,
            end_time TEXT,
            duration_seconds INTEGER
        )",
        [],
    )?;
    Ok(())
}

pub fn insert_entry(category: Category, start_time: &str) -> Result<i64> {
    let conn = get_connection()?;
    conn.execute(
        "INSERT INTO time_entries (category, start_time) VALUES (?1, ?2)",
        [category.as_str(), start_time],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn stop_entry(id: i64, end_time: &str, duration_seconds: i64) -> Result<()> {
    let conn = get_connection()?;
    conn.execute(
        "UPDATE time_entries SET end_time = ?1, duration_seconds = ?2 WHERE id = ?3",
        rusqlite::params![end_time, duration_seconds, id],
    )?;
    Ok(())
}

pub fn get_active_entry() -> Result<Option<TimeEntry>> {
    let conn = get_connection()?;
    let mut stmt = conn.prepare(
        "SELECT id, category, start_time, end_time, duration_seconds
         FROM time_entries
         WHERE end_time IS NULL
         ORDER BY id DESC
         LIMIT 1",
    )?;

    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        let category_str: String = row.get(1)?;
        let category = Category::from_str(&category_str).unwrap_or(Category::Sales);
        Ok(Some(TimeEntry {
            id: row.get(0)?,
            category,
            start_time: row.get(2)?,
            end_time: row.get(3)?,
            duration_seconds: row.get(4)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn get_entries_for_date(date: &str) -> Result<Vec<TimeEntry>> {
    let conn = get_connection()?;
    let mut stmt = conn.prepare(
        "SELECT id, category, start_time, end_time, duration_seconds
         FROM time_entries
         WHERE date(start_time) = date(?1) AND end_time IS NOT NULL
         ORDER BY start_time DESC",
    )?;

    let entries = stmt
        .query_map([date], |row| {
            let category_str: String = row.get(1)?;
            let category = Category::from_str(&category_str).unwrap_or(Category::Sales);
            Ok(TimeEntry {
                id: row.get(0)?,
                category,
                start_time: row.get(2)?,
                end_time: row.get(3)?,
                duration_seconds: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(entries)
}

pub fn get_all_entries() -> Result<Vec<TimeEntry>> {
    let conn = get_connection()?;
    let mut stmt = conn.prepare(
        "SELECT id, category, start_time, end_time, duration_seconds
         FROM time_entries
         WHERE end_time IS NOT NULL
         ORDER BY start_time DESC
         LIMIT 50",
    )?;

    let entries = stmt
        .query_map([], |row| {
            let category_str: String = row.get(1)?;
            let category = Category::from_str(&category_str).unwrap_or(Category::Sales);
            Ok(TimeEntry {
                id: row.get(0)?,
                category,
                start_time: row.get(2)?,
                end_time: row.get(3)?,
                duration_seconds: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(entries)
}

pub fn get_daily_summary(date: &str) -> Result<DailySummary> {
    let conn = get_connection()?;
    let mut stmt = conn.prepare(
        "SELECT category, COALESCE(SUM(duration_seconds), 0) as total
         FROM time_entries
         WHERE date(start_time) = date(?1) AND end_time IS NOT NULL
         GROUP BY category",
    )?;

    let mut summary = DailySummary {
        date: date.to_string(),
        sales_seconds: 0,
        marketing_seconds: 0,
        engineering_seconds: 0,
        product_seconds: 0,
        total_seconds: 0,
    };

    let rows = stmt.query_map([date], |row| {
        let category_str: String = row.get(0)?;
        let seconds: i64 = row.get(1)?;
        Ok((category_str, seconds))
    })?;

    for row in rows {
        let (category_str, seconds) = row?;
        match Category::from_str(&category_str) {
            Some(Category::Sales) => summary.sales_seconds = seconds,
            Some(Category::Marketing) => summary.marketing_seconds = seconds,
            Some(Category::Engineering) => summary.engineering_seconds = seconds,
            Some(Category::Product) => summary.product_seconds = seconds,
            None => {}
        }
    }

    summary.total_seconds = summary.sales_seconds
        + summary.marketing_seconds
        + summary.engineering_seconds
        + summary.product_seconds;

    Ok(summary)
}

pub fn delete_entry(id: i64) -> Result<()> {
    let conn = get_connection()?;
    conn.execute("DELETE FROM time_entries WHERE id = ?1", [id])?;
    Ok(())
}

pub fn insert_manual_entry(
    category: Category,
    start_time: &str,
    end_time: &str,
    duration_seconds: i64,
) -> Result<i64> {
    let conn = get_connection()?;
    conn.execute(
        "INSERT INTO time_entries (category, start_time, end_time, duration_seconds) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![category.as_str(), start_time, end_time, duration_seconds],
    )?;
    Ok(conn.last_insert_rowid())
}
