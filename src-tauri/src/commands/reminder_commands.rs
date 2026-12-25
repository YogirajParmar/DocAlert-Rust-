use crate::db::connection::get_connection;
use crate::session::Session;
use chrono::{Local, NaiveDate};
use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::State;
use tauri_plugin_notification::{NotificationExt, PermissionState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderResult {
    sent: usize,
    enabled: bool,
}

fn send_for_user(
    conn: &Connection,
    user_id: i32,
    today: NaiveDate,
    mut send: impl FnMut(&str) -> Result<(), String>,
) -> Result<usize, String> {
    let today_text = today.format("%Y-%m-%d").to_string();
    let cutoff_text = (today + chrono::Duration::days(15))
        .format("%Y-%m-%d")
        .to_string();
    let mut statement = conn
        .prepare(
            "SELECT id, vehicle_number, COALESCE(document_type, 'Document'), expiration_date
         FROM documents
         WHERE user_id = ?1 AND deleted = 0
           AND date(expiration_date) BETWEEN ?2 AND ?3
           AND NOT EXISTS (SELECT 1 FROM reminder_log WHERE user_id = ?1
               AND document_id = documents.id AND reminded_on = ?2)
         ORDER BY expiration_date, id",
        )
        .map_err(|e| e.to_string())?;
    let due = statement
        .query_map(params![user_id, today_text, cutoff_text], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;

    let mut sent = 0;
    for (id, vehicle, document_type, expires) in due {
        let Some(expiration) = expires
            .get(..10)
            .and_then(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let days = (expiration - today).num_days();
        let body = if days == 0 {
            format!("{document_type} for vehicle {vehicle} expires today")
        } else {
            format!("{document_type} for vehicle {vehicle} expires in {days} days")
        };
        send(&body)?;
        conn.execute("INSERT OR IGNORE INTO reminder_log (user_id, document_id, reminded_on) VALUES (?1, ?2, ?3)",
            params![user_id, id, today_text]).map_err(|e| e.to_string())?;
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
    let sent = send_for_user(
        &get_connection(&app),
        user_id,
        Local::now().date_naive(),
        |body| {
            app.notification()
                .builder()
                .title("DocAlert expiry reminder")
                .body(body)
                .show()
                .map_err(|e| e.to_string())
        },
    )?;
    Ok(ReminderResult {
        sent,
        enabled: true,
    })
}

#[cfg(test)]
mod tests {
    use super::send_for_user;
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
        assert_eq!(
            send_for_user(&conn, 1, today + chrono::Duration::days(1), |_| Ok(())).unwrap(),
            1
        );
    }
}
