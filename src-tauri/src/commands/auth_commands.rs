use crate::commands::reminder_commands::sync_badge;
use crate::db::connection::get_connection;
use crate::models::user::User;
use crate::repositories::user_repo;
use crate::session::Session;
use bcrypt::{hash, verify, DEFAULT_COST};
use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentUser {
    id: i32,
    first_name: String,
    last_name: String,
    email: String,
}

fn current_user(conn: &Connection, id: i32) -> Result<CurrentUser, String> {
    let user = user_repo::find_user_by_id(conn, id)
        .map_err(|e| format!("Database error: {e}"))?
        .ok_or("User not found")?;
    Ok(CurrentUser {
        id,
        first_name: user.first_name,
        last_name: user.last_name,
        email: user.email,
    })
}

fn authenticate(conn: &Connection, email: &str, password: &str) -> Result<i32, String> {
    let user = user_repo::find_user_by_email(conn, email)
        .map_err(|e| format!("Database error: {e}"))?
        .ok_or("Invalid email or password")?;

    let matches = if user.password.starts_with("$2") {
        verify(password, &user.password).unwrap_or(false)
    } else {
        !user.password.is_empty() && user.password == password
    };
    if !matches {
        return Err("Invalid email or password".into());
    }

    let id = user.id.ok_or("User has no ID")?;
    if !user.password.starts_with("$2") {
        let upgraded = hash(password, DEFAULT_COST).map_err(|e| e.to_string())?;
        user_repo::update_password(conn, id, &upgraded).map_err(|e| e.to_string())?;
    }
    Ok(id)
}

fn create_account(
    conn: &Connection,
    first_name: String,
    last_name: String,
    email: String,
    password: String,
) -> Result<i64, String> {
    if first_name.trim().is_empty()
        || last_name.trim().is_empty()
        || email.trim().is_empty()
        || password.len() < 8
    {
        return Err(
            "First name, last name, email, and a password of at least 8 characters are required"
                .into(),
        );
    }

    let user = User {
        id: None,
        first_name: first_name.trim().to_owned(),
        last_name: last_name.trim().to_owned(),
        email: email.trim().to_owned(),
        password: hash(password, DEFAULT_COST).map_err(|e| e.to_string())?,
        created_at: None,
        updated_at: None,
    };

    user_repo::create_user(conn, &user).map_err(|e| format!("Failed to create user: {e}"))
}

fn change_account_password(
    conn: &Connection,
    id: i32,
    current: &str,
    next: &str,
) -> Result<(), String> {
    if next.len() < 8 {
        return Err("New password must be at least 8 characters".into());
    }
    let user = user_repo::find_user_by_id(conn, id)
        .map_err(|e| format!("Database error: {e}"))?
        .ok_or("User not found")?;
    let matches = if user.password.starts_with("$2") {
        verify(current, &user.password).unwrap_or(false)
    } else {
        !user.password.is_empty() && user.password == current
    };
    if !matches {
        return Err("Current password is incorrect".into());
    }
    let next_hash = hash(next, DEFAULT_COST).map_err(|e| e.to_string())?;
    user_repo::update_password(conn, id, &next_hash)
        .map_err(|e| format!("Failed to change password: {e}"))
}

fn update_account_profile(
    conn: &Connection,
    id: i32,
    first_name: &str,
    last_name: &str,
) -> Result<CurrentUser, String> {
    let first_name = first_name.trim();
    let last_name = last_name.trim();
    if first_name.is_empty()
        || last_name.is_empty()
        || first_name.len() > 100
        || last_name.len() > 100
    {
        return Err("First and last name must each contain 1–100 characters".into());
    }
    if !user_repo::update_name(conn, id, first_name, last_name)
        .map_err(|e| format!("Failed to update profile: {e}"))?
    {
        return Err("User not found".into());
    }
    current_user(conn, id)
}

#[tauri::command]
pub fn update_profile(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    first_name: String,
    last_name: String,
) -> Result<CurrentUser, String> {
    let id = session.require_user_id()?;
    update_account_profile(&get_connection(&app), id, &first_name, &last_name)
}

#[tauri::command]
pub fn change_password(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    current_password: String,
    new_password: String,
) -> Result<(), String> {
    let id = session.current_user_id()?.ok_or("Please sign in")?;
    change_account_password(&get_connection(&app), id, &current_password, &new_password)
}

#[tauri::command]
pub fn login(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    email: String,
    password: String,
) -> Result<CurrentUser, String> {
    let conn = get_connection(&app);

    let id = authenticate(&conn, email.trim(), &password)?;
    let user = current_user(&conn, id)?;
    session.sign_in(id)?;
    sync_badge(&app, &conn, Some(id));
    Ok(user)
}

#[tauri::command]
pub fn get_current_user(
    app: tauri::AppHandle,
    session: State<'_, Session>,
) -> Result<Option<CurrentUser>, String> {
    let Some(id) = session.current_user_id()? else {
        return Ok(None);
    };
    let conn = get_connection(&app);
    match user_repo::find_user_by_id(&conn, id).map_err(|e| format!("Database error: {e}"))? {
        Some(user) => {
            sync_badge(&app, &conn, Some(id));
            Ok(Some(CurrentUser {
                id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
            }))
        }
        None => {
            session.sign_out()?;
            sync_badge(&app, &conn, None);
            Ok(None)
        }
    }
}

#[tauri::command]
pub fn logout(app: tauri::AppHandle, session: State<'_, Session>) -> Result<(), String> {
    session.sign_out()?;
    sync_badge(&app, &get_connection(&app), None);
    Ok(())
}

#[tauri::command]
pub fn signup(
    app: tauri::AppHandle,
    first_name: String,
    last_name: String,
    email: String,
    password: String,
) -> Result<String, String> {
    let conn = get_connection(&app);

    let user_id = create_account(&conn, first_name, last_name, email, password)?;

    Ok(format!("user_created_{}", user_id))
}

#[cfg(test)]
mod tests {
    use super::{authenticate, change_account_password, create_account, update_account_profile};
    use crate::db::migrations::migrate;
    use crate::repositories::user_repo;
    use rusqlite::Connection;

    #[test]
    fn signup_and_login_use_a_password_hash() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();

        let id = create_account(
            &conn,
            "New".into(),
            "User".into(),
            "new@example.test".into(),
            "secret123".into(),
        )
        .unwrap();
        let user = user_repo::find_user_by_email(&conn, "new@example.test")
            .unwrap()
            .unwrap();
        assert_ne!(user.password, "secret123");
        assert_eq!(
            authenticate(&conn, "new@example.test", "secret123").unwrap(),
            id as i32
        );
        assert!(authenticate(&conn, "new@example.test", "wrong").is_err());
    }

    #[test]
    fn password_change_requires_current_password() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let id = create_account(
            &conn,
            "New".into(),
            "User".into(),
            "new@example.test".into(),
            "secret123".into(),
        )
        .unwrap() as i32;
        assert!(change_account_password(&conn, id, "wrong", "newsecret123").is_err());
        assert!(change_account_password(&conn, id, "secret123", "short").is_err());
        assert!(change_account_password(&conn, id, "secret123", "newsecret123").is_ok());
        assert!(authenticate(&conn, "new@example.test", "secret123").is_err());
        assert_eq!(
            authenticate(&conn, "new@example.test", "newsecret123").unwrap(),
            id
        );
    }

    #[test]
    fn profile_update_changes_only_signed_in_user_name() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        let owner = create_account(
            &conn,
            "First".into(),
            "Owner".into(),
            "first@example.test".into(),
            "secret123".into(),
        )
        .unwrap() as i32;
        let other = create_account(
            &conn,
            "Other".into(),
            "User".into(),
            "other@example.test".into(),
            "secret123".into(),
        )
        .unwrap() as i32;
        assert!(update_account_profile(&conn, owner, " ", "New").is_err());
        let updated = update_account_profile(&conn, owner, " New ", " Name ").unwrap();
        assert_eq!(
            (
                updated.first_name.as_str(),
                updated.last_name.as_str(),
                updated.email.as_str()
            ),
            ("New", "Name", "first@example.test")
        );
        assert_eq!(
            user_repo::find_user_by_id(&conn, other)
                .unwrap()
                .unwrap()
                .first_name,
            "Other"
        );
        assert_eq!(
            authenticate(&conn, "first@example.test", "secret123").unwrap(),
            owner
        );
    }

    #[test]
    fn electron_schema_preserves_users_and_documents() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE users (
                id INTEGER PRIMARY KEY, firstName TEXT NOT NULL, lastName TEXT NOT NULL,
                password TEXT NOT NULL, email TEXT NOT NULL,
                createdAt TEXT NOT NULL, updatedAt TEXT NOT NULL
            );
            CREATE TABLE pucs (
                id INTEGER PRIMARY KEY, vehicleNumber TEXT NOT NULL, vehicleType TEXT NOT NULL,
                issueDate TEXT NOT NULL, expirationDate TEXT NOT NULL, documentType TEXT,
                userId INTEGER NOT NULL REFERENCES users(id), createdAt TEXT NOT NULL,
                updatedAt TEXT NOT NULL, deleted INTEGER NOT NULL DEFAULT 0, deletedAt TEXT
            );",
        )
        .unwrap();
        let old_hash = bcrypt::hash("legacy123", 4).unwrap();
        conn.execute(
            "INSERT INTO users VALUES (7, 'Old', 'User', ?1, 'old@example.test', '2025-01-01', '2025-01-02')",
            [&old_hash],
        )
        .unwrap();
        conn.execute_batch(
            "INSERT INTO pucs VALUES
             (9, 'AB-12-CD-3456', 'car', '2025-01-01', '2027-01-01', 'insurance',
              7, '2025-01-01', '2025-01-02', 0, NULL);",
        )
        .unwrap();
        conn.pragma_update(None, "foreign_keys", 1).unwrap();

        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();

        assert_eq!(
            authenticate(&conn, "old@example.test", "legacy123").unwrap(),
            7
        );
        let copied: (i64, i64) = conn
            .query_row("SELECT id, user_id FROM documents", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(copied, (9, 7));
        let foreign_keys: i64 = conn
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .unwrap();
        assert_eq!(foreign_keys, 1);
    }

    #[test]
    fn early_prototype_schema_keeps_records_and_accepts_signup() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT NOT NULL UNIQUE);
             CREATE TABLE documents (
                id INTEGER PRIMARY KEY, vehicle_number TEXT NOT NULL, vehicle_type TEXT NOT NULL,
                issue_date TEXT NOT NULL, expiration_date TEXT NOT NULL, document_type TEXT,
                user_id INTEGER NOT NULL REFERENCES users(id), deleted INTEGER NOT NULL DEFAULT 0,
                deleted_at TEXT, created_at TEXT, updated_at TEXT
             );
             INSERT INTO users VALUES (4, 'Early User', 'early@example.test');
             INSERT INTO documents VALUES (3, 'XY-12-ZZ-1234', 'bike', '2025-01-01',
                '2027-01-01', 'puc', 4, 0, NULL, '2025-01-01', '2025-01-01');",
        )
        .unwrap();

        migrate(&mut conn).unwrap();
        assert!(authenticate(&conn, "early@example.test", "anything").is_err());
        let owner: i64 = conn
            .query_row("SELECT user_id FROM documents WHERE id = 3", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(owner, 4);
        create_account(
            &conn,
            "Next".into(),
            "User".into(),
            "next@example.test".into(),
            "secret123".into(),
        )
        .unwrap();
        assert!(authenticate(&conn, "next@example.test", "secret123").is_ok());
    }
}
