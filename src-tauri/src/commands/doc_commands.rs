use crate::commands::reminder_commands::sync_badge;
use crate::db::connection::get_connection;
use crate::models::document::{Document, DocumentStats};
use crate::repositories::document_repo;
use crate::session::Session;
use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use tauri::State;

// ── Input Payloads ────────────────────────────────────────────────────────────

/// Payload for creating a new document.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentPayload {
    pub asset_id: Option<i64>,
    pub vehicle_number: String,
    pub vehicle_type: String,
    pub issue_date: String,
    pub expiration_date: String,
    pub document_type: Option<String>,
}

/// Payload for updating an existing document.
/// The signed-in user is read from the Tauri session.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDocumentPayload {
    pub asset_id: Option<i64>,
    pub vehicle_number: String,
    pub vehicle_type: String,
    pub issue_date: String,
    pub expiration_date: String,
    pub document_type: Option<String>,
}

// ── Commands ──────────────────────────────────────────────────────────────────

/// Return all non-deleted documents belonging to the signed-in user.
#[tauri::command]
pub fn get_all_documents(
    app: tauri::AppHandle,
    session: State<'_, Session>,
) -> Result<Vec<Document>, String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);

    document_repo::get_all_documents(&conn, user_id)
        .map_err(|e| format!("Failed to fetch documents: {e}"))
}

/// Return a single document by `id`, scoped to the signed-in user.
/// Errors with "Document not found" if it doesn't exist or belongs to another user.
#[tauri::command]
pub fn get_document(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    id: i32,
) -> Result<Document, String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);

    let doc = document_repo::get_document_by_id(&conn, id, user_id)
        .map_err(|e| format!("Database error: {e}"))?;

    doc.ok_or_else(|| "Document not found".into())
}

/// Create a new document. Returns the new document's `id`.
#[tauri::command]
pub fn create_document(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    payload: CreateDocumentPayload,
) -> Result<i64, String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);
    let (vehicle_number, vehicle_type) = resolve_vehicle(
        &conn,
        user_id,
        payload.asset_id,
        &payload.vehicle_number,
        &payload.vehicle_type,
    )?;
    validate_dates(&payload.issue_date, &payload.expiration_date)?;
    let document_type = resolve_document_type(&conn, user_id, payload.document_type)?;

    let doc = Document {
        id: None,
        asset_id: payload.asset_id,
        vehicle_number,
        vehicle_type,
        issue_date: payload.issue_date,
        expiration_date: payload.expiration_date,
        document_type,
        user_id,
        deleted: false,
        deleted_at: None,
        created_at: None,
        updated_at: None,
    };

    let id = document_repo::create_document(&conn, &doc)
        .map_err(|e| format!("Failed to create document: {e}"))?;
    sync_badge(&app, &conn, Some(user_id));
    Ok(id)
}

/// Update an existing document's fields.
/// Returns an error if the document doesn't exist or belongs to another user.
#[tauri::command]
pub fn update_document(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    id: i32,
    payload: UpdateDocumentPayload,
) -> Result<(), String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);
    let (vehicle_number, vehicle_type) = resolve_vehicle(
        &conn,
        user_id,
        payload.asset_id,
        &payload.vehicle_number,
        &payload.vehicle_type,
    )?;
    validate_dates(&payload.issue_date, &payload.expiration_date)?;
    let document_type = resolve_document_type(&conn, user_id, payload.document_type)?;

    // Build a partial Document just to carry the updatable fields into the repo.
    let doc = Document {
        id: Some(id),
        asset_id: payload.asset_id,
        vehicle_number,
        vehicle_type,
        issue_date: payload.issue_date,
        expiration_date: payload.expiration_date,
        document_type,
        user_id,
        deleted: false,
        deleted_at: None,
        created_at: None,
        updated_at: None,
    };

    let updated = document_repo::update_document(&conn, id, user_id, &doc)
        .map_err(|e| format!("Database error: {e}"))?;

    if updated {
        sync_badge(&app, &conn, Some(user_id));
        Ok(())
    } else {
        Err("Document not found or unauthorized".into())
    }
}

/// Soft-delete a document (sets `deleted = 1`, `deleted_at = now`).
/// Returns an error if the document doesn't exist or belongs to another user.
#[tauri::command]
pub fn delete_document(
    app: tauri::AppHandle,
    session: State<'_, Session>,
    id: i32,
) -> Result<(), String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);

    let deleted = document_repo::delete_document(&conn, id, user_id)
        .map_err(|e| format!("Database error: {e}"))?;

    if deleted {
        sync_badge(&app, &conn, Some(user_id));
        Ok(())
    } else {
        Err("Document not found or unauthorized".into())
    }
}

/// Return aggregated stats for the signed-in user:
/// total documents, expired documents, and documents expiring this month.
#[tauri::command]
pub fn get_document_stats(
    app: tauri::AppHandle,
    session: State<'_, Session>,
) -> Result<DocumentStats, String> {
    let user_id = session.require_user_id()?;
    let conn = get_connection(&app);

    document_repo::get_document_stats(&conn, user_id)
        .map_err(|e| format!("Failed to fetch document stats: {e}"))
}

fn resolve_vehicle(
    conn: &Connection,
    user_id: i32,
    asset_id: Option<i64>,
    number: &str,
    category: &str,
) -> Result<(String, String), String> {
    if let Some(id) = asset_id {
        let (number, category): (String, Option<String>) = conn
            .query_row(
                "SELECT vehicle_number, category FROM assets WHERE id = ?1 AND user_id = ?2",
                params![id, user_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Vehicle not found".to_owned())?;
        return category
            .map(|category| (number, category))
            .ok_or_else(|| "Set this vehicle's category before linking documents".into());
    }
    if number.trim().is_empty() || category.trim().is_empty() {
        return Err("Vehicle number and type are required".into());
    }
    Ok((number.trim().to_owned(), category.trim().to_owned()))
}

fn validate_dates(issue: &str, expiration: &str) -> Result<(), String> {
    let issue = NaiveDate::parse_from_str(issue, "%Y-%m-%d").map_err(|_| "Invalid issue date")?;
    let expiration =
        NaiveDate::parse_from_str(expiration, "%Y-%m-%d").map_err(|_| "Invalid expiration date")?;
    if expiration < issue {
        return Err("Expiration date precedes issue date".into());
    }
    Ok(())
}

fn resolve_document_type(
    conn: &Connection,
    user_id: i32,
    value: Option<String>,
) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.len() > 100 {
        return Err("Document type is too long".into());
    }
    conn.execute("INSERT OR IGNORE INTO dropdown_options(user_id, kind, label) VALUES (?1, 'document_type', ?2)", params![user_id, value]).map_err(|e| e.to_string())?;
    conn.query_row("SELECT label FROM dropdown_options WHERE user_id = ?1 AND kind = 'document_type' AND label = ?2 COLLATE NOCASE", params![user_id, value], |row| row.get(0)).map(Some).map_err(|e| e.to_string())
}
