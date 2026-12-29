use crate::db::connection::get_connection;
use crate::session::Session;
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    id: i64,
    kind: String,
    vehicle_number: String,
    category: Option<String>,
    purchase_date: Option<String>,
    age_override: Option<i32>,
    age: Option<i32>,
    location: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetPayload {
    vehicle_number: String,
    category: String,
    purchase_date: Option<String>,
    age_override: Option<i32>,
    location: String,
}

fn normalize_number(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(char::to_uppercase)
        .collect()
}

fn age(purchase: Option<&str>, override_age: Option<i32>) -> Option<i32> {
    override_age.or_else(|| {
        purchase
            .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
            .map(|date| {
                let today = Local::now().date_naive();
                today.year()
                    - date.year()
                    - i32::from((today.month(), today.day()) < (date.month(), date.day()))
            })
    })
}

fn map_asset(row: &rusqlite::Row) -> rusqlite::Result<Asset> {
    let purchase_date: Option<String> = row.get(4)?;
    let age_override: Option<i32> = row.get(5)?;
    Ok(Asset {
        id: row.get(0)?,
        kind: row.get(1)?,
        vehicle_number: row.get(2)?,
        category: row.get(3)?,
        age: age(purchase_date.as_deref(), age_override),
        purchase_date,
        age_override,
        location: row.get(6)?,
    })
}

fn load_asset(conn: &Connection, user_id: i32, id: i64) -> Result<Asset, String> {
    conn.query_row(
        "SELECT id, kind, vehicle_number, category, purchase_date, age_override, location
         FROM assets WHERE id = ?1 AND user_id = ?2",
        params![id, user_id],
        map_asset,
    )
    .optional()
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Asset not found".into())
}

fn validate(
    payload: &AssetPayload,
) -> Result<(String, String, String, Option<String>, String), String> {
    let number = payload.vehicle_number.trim();
    let normalized = normalize_number(number);
    if normalized.is_empty()
        || normalized.len() > 40
        || !normalized.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return Err("Enter a valid vehicle number using letters, digits, spaces or hyphens".into());
    }
    let category = payload.category.trim();
    let location = payload.location.trim();
    if category.is_empty() || location.is_empty() || category.len() > 100 || location.len() > 100 {
        return Err("Category and plant/location are required (up to 100 characters)".into());
    }
    if payload
        .age_override
        .is_some_and(|value| !(0..=200).contains(&value))
    {
        return Err("Age override must be between 0 and 200".into());
    }
    let purchase = payload
        .purchase_date
        .as_deref()
        .filter(|value| !value.is_empty());
    if let Some(value) = purchase {
        let date =
            NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| "Invalid purchase date")?;
        if date > Local::now().date_naive() {
            return Err("Purchase date cannot be in the future".into());
        }
    }
    Ok((
        number.to_owned(),
        normalized,
        category.to_owned(),
        purchase.map(str::to_owned),
        location.to_owned(),
    ))
}

fn save_option(conn: &Connection, user_id: i32, kind: &str, value: &str) -> Result<String, String> {
    if !["category", "location", "document_type"].contains(&kind) {
        return Err("Invalid option type".into());
    }
    let value = value.trim();
    if value.is_empty() || value.len() > 100 {
        return Err("Option must contain 1–100 characters".into());
    }
    conn.execute(
        "INSERT OR IGNORE INTO dropdown_options(user_id, kind, label) VALUES (?1, ?2, ?3)",
        params![user_id, kind, value],
    )
    .map_err(|e| e.to_string())?;
    conn.query_row("SELECT label FROM dropdown_options WHERE user_id = ?1 AND kind = ?2 AND label = ?3 COLLATE NOCASE", params![user_id, kind, value], |row| row.get(0)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_assets(
    app: tauri::AppHandle,
    session: State<'_, Session>,
) -> Result<Vec<Asset>, String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);
    let mut stmt = conn.prepare("SELECT id, kind, vehicle_number, category, purchase_date, age_override, location FROM assets WHERE user_id = ?1 ORDER BY vehicle_number COLLATE NOCASE").map_err(|e| e.to_string())?;
    let result = stmt
        .query_map([user_id], map_asset)
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string());
    result
}

#[tauri::command]
pub fn create_asset(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    payload: AssetPayload,
) -> Result<Asset, String> {
    let user_id = session.require_user_id()?;
    let (number, normalized, category, purchase, location) = validate(&payload)?;
    let mut conn = get_connection(&app);
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("INSERT INTO assets(user_id, vehicle_number, normalized_number, category, purchase_date, age_override, location) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", params![user_id, number, normalized, category, purchase, payload.age_override, location])
        .map_err(|e| if e.to_string().contains("UNIQUE") { "A vehicle with this registration already exists".into() } else { e.to_string() })?;
    let id = tx.last_insert_rowid();
    save_option(&tx, user_id, "category", &category)?;
    save_option(&tx, user_id, "location", &location)?;
    tx.commit().map_err(|e| e.to_string())?;
    load_asset(&conn, user_id, id)
}

#[tauri::command]
pub fn update_asset(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    id: i64,
    payload: AssetPayload,
) -> Result<Asset, String> {
    let user_id = session.require_user_id()?;
    let (number, normalized, category, purchase, location) = validate(&payload)?;
    let mut conn = get_connection(&app);
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let affected = tx.execute("UPDATE assets SET vehicle_number = ?1, normalized_number = ?2, category = ?3, purchase_date = ?4, age_override = ?5, location = ?6, updated_at = CURRENT_TIMESTAMP WHERE id = ?7 AND user_id = ?8", params![number, normalized, category, purchase, payload.age_override, location, id, user_id])
        .map_err(|e| if e.to_string().contains("UNIQUE") { "A vehicle with this registration already exists".into() } else { e.to_string() })?;
    if affected == 0 {
        return Err("Asset not found".into());
    }
    tx.execute("UPDATE documents SET vehicle_number = ?1, vehicle_type = ?2, updated_at = CURRENT_TIMESTAMP WHERE asset_id = ?3 AND user_id = ?4", params![number, category, id, user_id]).map_err(|e| e.to_string())?;
    save_option(&tx, user_id, "category", &category)?;
    save_option(&tx, user_id, "location", &location)?;
    tx.commit().map_err(|e| e.to_string())?;
    load_asset(&conn, user_id, id)
}

#[tauri::command]
pub fn delete_asset(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    id: i64,
) -> Result<(), String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM documents WHERE asset_id = ?1 AND user_id = ?2",
            params![id, user_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if count > 0 {
        return Err(format!("This vehicle has {count} associated document(s). Remove or reassign them before deleting it."));
    }
    if conn
        .execute(
            "DELETE FROM assets WHERE id = ?1 AND user_id = ?2",
            params![id, user_id],
        )
        .map_err(|e| e.to_string())?
        == 0
    {
        return Err("Asset not found".into());
    }
    Ok(())
}

#[tauri::command]
pub fn list_dropdown_options(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    kind: String,
) -> Result<Vec<String>, String> {
    let user_id = session.require_user_id()?;
    if !["category", "location", "document_type"].contains(&kind.as_str()) {
        return Err("Invalid option type".into());
    }
    let conn = get_connection(&app);
    let mut stmt = conn.prepare("SELECT label FROM dropdown_options WHERE user_id = ?1 AND kind = ?2 ORDER BY label COLLATE NOCASE").map_err(|e| e.to_string())?;
    let mut options: Vec<String> = stmt
        .query_map(params![user_id, kind], |row| row.get(0))
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<_>>()
        .map_err(|e| e.to_string())?;
    if kind == "document_type" {
        for default in ["PUC", "RC", "Insurance"] {
            if !options
                .iter()
                .any(|item| item.eq_ignore_ascii_case(default))
            {
                options.push(default.into());
            }
        }
    }
    if kind == "location" {
        for default in ["Chickhli", "Songadh"] {
            if !options
                .iter()
                .any(|item| item.eq_ignore_ascii_case(default))
            {
                options.push(default.into());
            }
        }
    }
    options.sort_by_key(|value| value.to_lowercase());
    Ok(options)
}

#[tauri::command]
pub fn create_dropdown_option(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    kind: String,
    label: String,
) -> Result<String, String> {
    save_option(
        &get_connection(&app),
        session.require_user_id()?,
        &kind,
        &label,
    )
}

#[cfg(test)]
mod tests {
    use super::{normalize_number, save_option, validate, AssetPayload};
    use crate::db::migrations::migrate;
    use crate::repositories::document_repo;
    use rusqlite::Connection;

    #[test]
    fn registration_and_options_are_unique_per_owner() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO users(id, first_name, last_name, email, password) VALUES
            (1, 'A', 'B', 'a@test', 'hash'), (2, 'C', 'D', 'b@test', 'hash');",
        )
        .unwrap();
        assert_eq!(normalize_number(" gj-01 ab 1234 "), "GJ01AB1234");
        let payload = AssetPayload {
            vehicle_number: "GJ-01 AB 1234".into(),
            category: "Truck".into(),
            purchase_date: Some("2020-01-01".into()),
            age_override: None,
            location: "Chickhli".into(),
        };
        assert!(validate(&payload).is_ok());
        conn.execute("INSERT INTO assets(user_id, vehicle_number, normalized_number, category) VALUES (1, 'GJ-01 AB 1234', 'GJ01AB1234', 'Truck')", []).unwrap();
        assert!(conn.execute("INSERT INTO assets(user_id, vehicle_number, normalized_number, category) VALUES (1, 'gj01ab1234', 'GJ01AB1234', 'Truck')", []).is_err());
        conn.execute("INSERT INTO assets(user_id, vehicle_number, normalized_number, category) VALUES (2, 'gj01ab1234', 'GJ01AB1234', 'Truck')", []).unwrap();
        assert_eq!(
            save_option(&conn, 1, "document_type", "Insurance").unwrap(),
            "Insurance"
        );
        assert_eq!(
            save_option(&conn, 1, "document_type", "insurance").unwrap(),
            "Insurance"
        );
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM dropdown_options WHERE user_id = 1 AND kind = 'document_type'", [], |row| row.get::<_, i64>(0)).unwrap(), 1);
    }

    #[test]
    fn linked_documents_read_current_asset_and_enforce_owner() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn.execute_batch("INSERT INTO users(id, first_name, last_name, email, password) VALUES
            (1, 'A', 'B', 'a@test', 'hash'), (2, 'C', 'D', 'b@test', 'hash');
            INSERT INTO assets(id, user_id, vehicle_number, normalized_number, category) VALUES
            (7, 1, 'GJ-01', 'GJ01', 'Truck');
            INSERT INTO documents(id, vehicle_number, vehicle_type, issue_date, expiration_date, user_id, asset_id)
            VALUES (1, 'old', 'old', '2025-01-01', '2027-01-01', 1, 7);")
            .unwrap();
        let doc = document_repo::get_document_by_id(&conn, 1, 1)
            .unwrap()
            .unwrap();
        assert_eq!(
            (doc.vehicle_number.as_str(), doc.vehicle_type.as_str()),
            ("GJ-01", "Truck")
        );
        conn.execute(
            "UPDATE assets SET vehicle_number = 'GJ-02', category = 'Van' WHERE id = 7",
            [],
        )
        .unwrap();
        let doc = document_repo::get_document_by_id(&conn, 1, 1)
            .unwrap()
            .unwrap();
        assert_eq!(
            (doc.vehicle_number.as_str(), doc.vehicle_type.as_str()),
            ("GJ-02", "Van")
        );
        assert!(conn.execute("INSERT INTO documents(vehicle_number, vehicle_type, issue_date, expiration_date, user_id, asset_id) VALUES ('x','x','2025-01-01','2027-01-01',2,7)", []).is_err());
        assert!(conn.execute("DELETE FROM assets WHERE id = 7", []).is_err());
    }
}
