use crate::commands::reminder_commands::sync_badge;
use crate::db::connection::get_connection;
use crate::models::document::{Document, DocumentStats};
use crate::repositories::document_repo;
use crate::session::Session;
use serde::Deserialize;
use tauri::State;

// ── Input Payloads ────────────────────────────────────────────────────────────

/// Payload for creating a new document.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDocumentPayload {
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

    let doc = Document {
        id: None,
        vehicle_number: payload.vehicle_number,
        vehicle_type: payload.vehicle_type,
        issue_date: payload.issue_date,
        expiration_date: payload.expiration_date,
        document_type: payload.document_type,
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

    // Build a partial Document just to carry the updatable fields into the repo.
    let doc = Document {
        id: Some(id),
        vehicle_number: payload.vehicle_number,
        vehicle_type: payload.vehicle_type,
        issue_date: payload.issue_date,
        expiration_date: payload.expiration_date,
        document_type: payload.document_type,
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
