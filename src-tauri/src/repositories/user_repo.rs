use crate::models::user::User;
use rusqlite::{Connection, Result};

pub fn find_user_by_email(conn: &Connection, email: &str) -> Result<Option<User>> {
    let mut stmt = conn.prepare(
        "SELECT id, first_name, last_name, email, password, created_at, updated_at
         FROM users WHERE email = ?1",
    )?;

    let mut rows = stmt.query([email])?;

    if let Some(row) = rows.next()? {
        Ok(Some(User {
            id: row.get(0)?,
            first_name: row.get(1)?,
            last_name: row.get(2)?,
            email: row.get(3)?,
            password: row.get(4)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn find_user_by_id(conn: &Connection, id: i32) -> Result<Option<User>> {
    let mut statement = conn.prepare(
        "SELECT id, first_name, last_name, email, password, created_at, updated_at
         FROM users WHERE id = ?1",
    )?;
    let mut rows = statement.query([id])?;
    if let Some(row) = rows.next()? {
        Ok(Some(User {
            id: row.get(0)?,
            first_name: row.get(1)?,
            last_name: row.get(2)?,
            email: row.get(3)?,
            password: row.get(4)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn update_name(conn: &Connection, id: i32, first_name: &str, last_name: &str) -> Result<bool> {
    Ok(conn.execute(
        "UPDATE users SET first_name = ?1, last_name = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?3",
        (first_name, last_name, id),
    )? > 0)
}

pub fn update_password(conn: &Connection, id: i32, password: &str) -> Result<()> {
    conn.execute(
        "UPDATE users SET password = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        (password, id),
    )?;
    Ok(())
}

pub fn create_user(conn: &Connection, user: &User) -> Result<i64, rusqlite::Error> {
    conn.execute(
        "
        INSERT INTO users (first_name, last_name, email, password)
        VALUES (?1, ?2, ?3, ?4)
        ",
        (
            &user.first_name,
            &user.last_name,
            &user.email,
            &user.password,
        ),
    )?;

    Ok(conn.last_insert_rowid())
}
