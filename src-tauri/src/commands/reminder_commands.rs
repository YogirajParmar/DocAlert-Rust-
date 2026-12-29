use crate::db::connection::get_connection;
use crate::session::Session;
use chrono::{Local, NaiveDate};
use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::State;
use tauri_plugin_notification::{NotificationExt, PermissionState};

const NOTIFICATION_DAYS: i64 = 15;

struct DueDocument {
    id: i64,
    vehicle: String,
    document_type: String,
    expires: String,
    reminded_today: bool,
}

fn due_documents(
    conn: &Connection,
    user_id: i32,
    today: NaiveDate,
) -> Result<Vec<DueDocument>, String> {
    let today_text = today.format("%Y-%m-%d").to_string();
    let cutoff_text = (today + chrono::Duration::days(NOTIFICATION_DAYS))
        .format("%Y-%m-%d")
        .to_string();
    let mut statement = conn.prepare(
        "SELECT documents.id, COALESCE(assets.vehicle_number, documents.vehicle_number), COALESCE(document_type, 'Document'), expiration_date,
                reminder_log.document_id IS NOT NULL
         FROM documents
         LEFT JOIN assets ON assets.id = documents.asset_id AND assets.user_id = documents.user_id
         LEFT JOIN reminder_log ON reminder_log.user_id = documents.user_id
             AND reminder_log.document_id = documents.id AND reminder_log.reminded_on = ?2
         WHERE documents.user_id = ?1 AND documents.deleted = 0
           AND date(expiration_date) BETWEEN ?2 AND ?3
         ORDER BY expiration_date, documents.id",
    ).map_err(|e| e.to_string())?;
    let due = statement
        .query_map(params![user_id, today_text, cutoff_text], |row| {
            Ok(DueDocument {
                id: row.get(0)?,
                vehicle: row.get(1)?,
                document_type: row.get(2)?,
                expires: row.get(3)?,
                reminded_today: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    Ok(due)
}

#[cfg(windows)]
fn show_badge(app: &tauri::AppHandle, count: usize) {
    if let Err(error) = crate::taskbar_badge::set_count(app, count) {
        tauri_plugin_log::log::warn!("Taskbar badge update failed: {error}");
    }
}

#[cfg(not(windows))]
fn show_badge(_app: &tauri::AppHandle, _count: usize) {}

/// Refresh the Windows badge after a document or session change.
#[cfg(windows)]
pub fn sync_badge(app: &tauri::AppHandle, conn: &Connection, user_id: Option<i32>) {
    let count = user_id.and_then(
        |id| match due_documents(conn, id, Local::now().date_naive()) {
            Ok(due) => Some(due.len()),
            Err(error) => {
                tauri_plugin_log::log::warn!("Taskbar badge count failed: {error}");
                None
            }
        },
    );
    if let Some(count) = count.or_else(|| user_id.is_none().then_some(0)) {
        show_badge(app, count);
    }
}

#[cfg(not(windows))]
pub fn sync_badge(_app: &tauri::AppHandle, _conn: &Connection, _user_id: Option<i32>) {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderResult {
    sent: usize,
    enabled: bool,
}

#[cfg(test)]
fn send_for_user(
    conn: &Connection,
    user_id: i32,
    today: NaiveDate,
    mut send: impl FnMut(&str) -> Result<(), String>,
) -> Result<usize, String> {
    let due = due_documents(conn, user_id, today)?;
    send_due(conn, user_id, today, &due, &mut send)
}

fn send_due(
    conn: &Connection,
    user_id: i32,
    today: NaiveDate,
    due: &[DueDocument],
    send: &mut impl FnMut(&str) -> Result<(), String>,
) -> Result<usize, String> {
    let today_text = today.format("%Y-%m-%d").to_string();
    let mut sent = 0;
    for document in due {
        if document.reminded_today {
            continue;
        }
        let Some(expiration) = document
            .expires
            .get(..10)
            .and_then(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let days = (expiration - today).num_days();
        let body = if days == 0 {
            format!(
                "{} for vehicle {} expires today",
                document.document_type, document.vehicle
            )
        } else {
            format!(
                "{} for vehicle {} expires in {days} days",
                document.document_type, document.vehicle
            )
        };
        send(&body)?;
        conn.execute("INSERT OR IGNORE INTO reminder_log (user_id, document_id, reminded_on) VALUES (?1, ?2, ?3)",
            params![user_id, document.id, today_text]).map_err(|e| e.to_string())?;
        sent += 1;
    }
    Ok(sent)
}

#[tauri::command]
pub fn send_due_reminders(
    app: tauri::AppHandle,
    session: State<'_, Session>,
) -> Result<ReminderResult, String> {
    let user_id = session.current_user_id()?.ok_or("Please sign in")?;
    let conn = get_connection(&app);
    let today = Local::now().date_naive();
    let due = due_documents(&conn, user_id, today)?;
    show_badge(&app, due.len());
    if app
        .notification()
        .permission_state()
        .map_err(|e| e.to_string())?
        != PermissionState::Granted
    {
        return Ok(ReminderResult {
            sent: 0,
            enabled: false,
        });
    }
    let sent = send_due(&conn, user_id, today, &due, &mut |body| {
        app.notification()
            .builder()
            .title("DocAlert expiry reminder")
            .body(body)
            .show()
            .map_err(|e| e.to_string())
    })?;
    Ok(ReminderResult {
        sent,
        enabled: true,
    })
}

#[cfg(test)]
mod tests {
    use super::{due_documents, send_for_user};
    use crate::db::migrations::migrate;
    use rusqlite::Connection;

    #[test]
    fn reminders_only_send_once_per_document_per_day_for_owner() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch("INSERT INTO users (id, first_name, last_name, email, password) VALUES
            (1, 'A', 'A', 'a@test', 'hash'), (2, 'B', 'B', 'b@test', 'hash');
            INSERT INTO documents (id, vehicle_number, vehicle_type, issue_date, expiration_date, user_id, deleted) VALUES
            (1, 'due', 'car', '2026-01-01', '2026-12-30', 1, 0),
            (2, 'later', 'car', '2026-01-01', '2027-01-15', 1, 0),
            (3, 'other', 'car', '2026-01-01', '2026-12-30', 2, 0),
            (4, 'deleted', 'car', '2026-01-01', '2026-12-30', 1, 1);").unwrap();
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let mut messages = Vec::new();
        assert_eq!(
            send_for_user(&conn, 1, today, |body| {
                messages.push(body.to_owned());
                Ok(())
            })
            .unwrap(),
            1
        );
        assert!(messages[0].contains("due"));
        assert_eq!(send_for_user(&conn, 1, today, |_| Ok(())).unwrap(), 0);
        let due = due_documents(&conn, 1, today).unwrap();
        assert_eq!(due.len(), 1);
        assert!(due[0].reminded_today);
        assert_eq!(
            send_for_user(&conn, 1, today + chrono::Duration::days(1), |_| Ok(())).unwrap(),
            1
        );
    }

    #[test]
    fn badge_count_uses_notification_window_and_unique_live_documents() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch("INSERT INTO users (id, first_name, last_name, email, password) VALUES
            (1, 'A', 'A', 'a@test', 'hash'), (2, 'B', 'B', 'b@test', 'hash');
            INSERT INTO documents (id, vehicle_number, vehicle_type, issue_date, expiration_date, user_id, deleted) VALUES
            (1, 'today', 'car', '2026-01-01', '2026-12-25', 1, 0),
            (2, 'cutoff', 'car', '2026-01-01', '2027-01-09', 1, 0),
            (3, 'later', 'car', '2026-01-01', '2027-01-10', 1, 0),
            (4, 'expired', 'car', '2026-01-01', '2026-12-24', 1, 0),
            (5, 'deleted', 'car', '2026-01-01', '2026-12-25', 1, 1),
            (6, 'other user', 'car', '2026-01-01', '2026-12-25', 2, 0);
            INSERT INTO reminder_log (user_id, document_id, reminded_on) VALUES
            (1, 1, '2026-12-25'), (1, 1, '2026-12-24');").unwrap();
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        assert_eq!(due_documents(&conn, 1, today).unwrap().len(), 2);
        assert_eq!(due_documents(&conn, 2, today).unwrap().len(), 1);
    }
}
