use crate::commands::reminder_commands::sync_badge;
use crate::db::connection::get_connection;
use crate::models::document::Document;
use crate::repositories::document_repo;
use crate::session::Session;
use chrono::{DateTime, NaiveDate, Utc};
use csv::{ReaderBuilder, StringRecord, WriterBuilder};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;
use tauri_plugin_dialog::DialogExt;

const HEADERS: [&str; 10] = [
    "userId",
    "vehicleNumber",
    "vehicleType",
    "documentType",
    "issueDate",
    "expirationDate",
    "deleted",
    "deletedAt",
    "createdAt",
    "updatedAt",
];

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExportFilters {
    vehicle_number: String,
    vehicle_type: String,
    document_type: String,
    issue_date_from: String,
    issue_date_to: String,
    expiration_date_from: String,
    expiration_date_to: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    inserted: usize,
    skipped: usize,
    errors: Vec<ImportRowError>,
}

#[derive(Serialize)]
pub struct ImportRowError {
    row: usize,
    issues: Vec<String>,
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .or_else(|| {
            DateTime::parse_from_rfc3339(value)
                .ok()
                .map(|value| value.date_naive())
        })
}

fn contains(value: &str, filter: &str) -> bool {
    value.to_lowercase().contains(&filter.trim().to_lowercase())
}

fn in_range(value: &str, from: &str, to: &str) -> bool {
    if from.is_empty() && to.is_empty() {
        return true;
    }
    let Some(value) = parse_date(value) else {
        return false;
    };
    (from.is_empty() || parse_date(from).is_some_and(|from| value >= from))
        && (to.is_empty() || parse_date(to).is_some_and(|to| value <= to))
}

fn matches_filters(document: &Document, filters: &ExportFilters) -> bool {
    contains(&document.vehicle_number, &filters.vehicle_number)
        && contains(&document.vehicle_type, &filters.vehicle_type)
        && contains(
            document.document_type.as_deref().unwrap_or(""),
            &filters.document_type,
        )
        && in_range(
            &document.issue_date,
            &filters.issue_date_from,
            &filters.issue_date_to,
        )
        && in_range(
            &document.expiration_date,
            &filters.expiration_date_from,
            &filters.expiration_date_to,
        )
}

fn export_for_user(
    conn: &Connection,
    user_id: i32,
    filters: &ExportFilters,
) -> Result<String, String> {
    for value in [
        &filters.issue_date_from,
        &filters.issue_date_to,
        &filters.expiration_date_from,
        &filters.expiration_date_to,
    ] {
        if !value.is_empty() && parse_date(value).is_none() {
            return Err(format!("Invalid date filter: {value}"));
        }
    }
    let mut documents = document_repo::get_all_documents(conn, user_id)
        .map_err(|e| format!("Failed to load documents: {e}"))?;
    documents.retain(|document| matches_filters(document, filters));
    documents.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| b.id.cmp(&a.id))
    });

    let mut writer = WriterBuilder::new().from_writer(Vec::new());
    writer.write_record(HEADERS).map_err(|e| e.to_string())?;
    for document in documents {
        writer
            .write_record([
                document.user_id.to_string(),
                document.vehicle_number,
                document.vehicle_type,
                document.document_type.unwrap_or_default(),
                document.issue_date,
                document.expiration_date,
                "false".to_owned(),
                String::new(),
                document.created_at.unwrap_or_default(),
                document.updated_at.unwrap_or_default(),
            ])
            .map_err(|e| e.to_string())?;
    }
    let bytes = writer.into_inner().map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

fn column(record: &StringRecord, headers: &[String], name: &str) -> String {
    headers
        .iter()
        .position(|header| header == name)
        .and_then(|index| record.get(index))
        .unwrap_or("")
        .trim()
        .to_owned()
}

fn import_for_user(
    conn: &mut Connection,
    user_id: i32,
    content: &str,
) -> Result<ImportResult, String> {
    if content.len() > 50 * 1024 * 1024 {
        return Err("CSV file exceeds 50 MB".into());
    }
    let mut reader = ReaderBuilder::new()
        .flexible(true)
        .from_reader(content.as_bytes());
    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|header| header.trim().to_ascii_lowercase())
        .collect();
    for required in [
        "vehiclenumber",
        "vehicletype",
        "issuedate",
        "expirationdate",
    ] {
        if !headers.iter().any(|header| header == required) {
            return Err(format!("CSV is missing required column: {required}"));
        }
    }

    let transaction = conn.transaction().map_err(|e| e.to_string())?;
    let mut result = ImportResult {
        inserted: 0,
        skipped: 0,
        errors: Vec::new(),
    };
    for (index, row) in reader.records().enumerate() {
        let row_number = index + 2;
        let record = row.map_err(|e| format!("Invalid CSV at row {row_number}: {e}"))?;
        let vehicle_number = column(&record, &headers, "vehiclenumber");
        let vehicle_type = column(&record, &headers, "vehicletype");
        let document_type = column(&record, &headers, "documenttype");
        let issue_date = column(&record, &headers, "issuedate");
        let expiration_date = column(&record, &headers, "expirationdate");
        let mut issues = Vec::new();
        if vehicle_number.is_empty() {
            issues.push("vehicleNumber is required".to_owned());
        }
        if vehicle_type.is_empty() {
            issues.push("vehicleType is required".to_owned());
        }
        let issue = parse_date(&issue_date);
        let expiration = parse_date(&expiration_date);
        if issue.is_none() {
            issues.push("issueDate is invalid".to_owned());
        }
        if expiration.is_none() {
            issues.push("expirationDate is invalid".to_owned());
        }
        if let (Some(issue), Some(expiration)) = (issue, expiration) {
            if expiration < issue {
                issues.push("expirationDate precedes issueDate".to_owned());
            }
        }
        if !issues.is_empty() {
            result.errors.push(ImportRowError {
                row: row_number,
                issues,
            });
            result.skipped += 1;
            continue;
        }

        let asset: Option<(i64, String, String)> = transaction
            .query_row(
                "SELECT id, vehicle_number, category FROM assets WHERE user_id = ?1
             AND normalized_number = upper(replace(replace(trim(?2), ' ', ''), '-', ''))
             AND category = ?3 COLLATE NOCASE",
                params![user_id, vehicle_number, vehicle_type],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let (asset_id, number, category) = match asset {
            Some((id, number, category)) => (Some(id), number, category),
            None => (None, vehicle_number, vehicle_type),
        };
        match transaction.execute(
            "INSERT INTO documents (vehicle_number, vehicle_type, issue_date, expiration_date, document_type, user_id, asset_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![number, category, issue_date, expiration_date,
                if document_type.is_empty() { None } else { Some(document_type.as_str()) }, user_id, asset_id],
        ) {
            Ok(_) => {
                result.inserted += 1;
                if !document_type.is_empty() && document_type.len() <= 100 {
                    transaction.execute("INSERT OR IGNORE INTO dropdown_options(user_id, kind, label) VALUES (?1, 'document_type', ?2)", params![user_id, document_type]).map_err(|e| e.to_string())?;
                }
            },
            Err(error) => {
                result.errors.push(ImportRowError { row: row_number, issues: vec![error.to_string()] });
                result.skipped += 1;
            }
        }
    }
    transaction.commit().map_err(|e| e.to_string())?;
    Ok(result)
}

#[tauri::command]
pub fn export_documents_csv(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    filters: ExportFilters,
) -> Result<String, String> {
    let user_id = session.require_user_id()?;
    export_for_user(&get_connection(&app), user_id, &filters)
}

#[tauri::command]
pub fn save_documents_csv(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    filters: ExportFilters,
) -> Result<bool, String> {
    let user_id = session.require_user_id()?;
    let content = export_for_user(&get_connection(&app), user_id, &filters)?;
    let filename = format!("puc_export_{}.csv", Utc::now().format("%Y%m%d_%H%M%S"));
    let destination = app
        .dialog()
        .file()
        .add_filter("CSV", &["csv"])
        .set_file_name(&filename)
        .blocking_save_file();
    let Some(destination) = destination else {
        return Ok(false);
    };
    let path = destination.into_path().map_err(|e| e.to_string())?;
    std::fs::write(path, content).map_err(|e| format!("Failed to save CSV: {e}"))?;
    Ok(true)
}

#[tauri::command]
pub fn import_documents_csv(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    csv_content: String,
) -> Result<ImportResult, String> {
    let user_id = session.require_user_id()?;
    let mut conn = get_connection(&app);
    let result = import_for_user(&mut conn, user_id, &csv_content)?;
    if result.inserted > 0 {
        sync_badge(&app, &conn, Some(user_id));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{export_for_user, import_for_user, ExportFilters};
    use crate::db::migrations::migrate;
    use rusqlite::Connection;

    #[test]
    fn csv_import_links_matching_asset_and_saves_document_type() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO users(id, first_name, last_name, email, password) VALUES
            (1, 'One', 'User', 'one@example.test', 'hash');
            INSERT INTO assets(id, user_id, vehicle_number, normalized_number, category) VALUES
            (7, 1, 'GJ-01', 'GJ01', 'Truck');",
        )
        .unwrap();
        let csv = "vehicleNumber,vehicleType,documentType,issueDate,expirationDate\n                   gj01,truck,Permit,2025-01-01,2027-01-01\n";
        let result = import_for_user(&mut conn, 1, csv).unwrap();
        assert_eq!(result.inserted, 1);
        let (asset_id, number): (i64, String) = conn
            .query_row(
                "SELECT asset_id, vehicle_number FROM documents",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!((asset_id, number.as_str()), (7, "GJ-01"));
        assert_eq!(
            conn.query_row(
                "SELECT label FROM dropdown_options WHERE kind = 'document_type'",
                [],
                |row| row.get::<_, String>(0)
            )
            .unwrap(),
            "Permit"
        );
    }

    #[test]
    fn csv_import_accepts_original_headers_and_scopes_rows_to_current_user() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch(
            "INSERT INTO users (id, first_name, last_name, email, password) VALUES
             (1, 'One', 'User', 'one@example.test', 'hash'),
             (2, 'Two', 'User', 'two@example.test', 'hash');",
        )
        .unwrap();
        let csv = "userId,vehicleNumber,vehicleType,documentType,issueDate,expirationDate,deleted,deletedAt,createdAt,updatedAt\n\
            2,\"AB,12\",car,insurance,2025-01-01,2027-01-01,false,,2025-01-01,2025-01-01\n\
            2,,bike,puc,2025-01-01,2027-01-01,false,,2025-01-01,2025-01-01\n";
        let result = import_for_user(&mut conn, 1, csv).unwrap();
        assert_eq!((result.inserted, result.skipped), (1, 1));
        let owner: i64 = conn
            .query_row("SELECT user_id FROM documents", [], |row| row.get(0))
            .unwrap();
        assert_eq!(owner, 1);
        let exported = export_for_user(&conn, 1, &ExportFilters::default()).unwrap();
        assert!(exported.contains("\"AB,12\""));
        assert!(exported.starts_with("userId,vehicleNumber"));
        assert_eq!(
            export_for_user(&conn, 2, &ExportFilters::default())
                .unwrap()
                .lines()
                .count(),
            1
        );
    }
}
