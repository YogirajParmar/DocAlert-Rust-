use crate::models::document::Document;
use crate::models::document::DocumentStats;
use chrono::NaiveDate;
use rusqlite::{Connection, Result};

// ── Helpers ─────────────────────────────────────────────────────────────────

/// Electron stored calendar dates as timestamps such as
/// `2025-09-21 00:00:00.000 +00:00`. Return the calendar date expected by
/// the frontend's date inputs without changing the stored legacy value.
fn calendar_date(value: String) -> String {
    if let Some((date, suffix)) = value.get(..10).zip(value.get(10..)) {
        if (suffix.is_empty() || suffix.starts_with('T') || suffix.starts_with(' '))
            && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
        {
            return date.to_owned();
        }
    }
    value
}

/// Map a rusqlite `Row` into a `Document`.
/// Column order must match every SELECT in this file.
fn map_row(row: &rusqlite::Row) -> rusqlite::Result<Document> {
    Ok(Document {
        id: row.get(0)?,
        asset_id: row.get(11)?,
        vehicle_number: row.get(1)?,
        vehicle_type: row.get(2)?,
        issue_date: calendar_date(row.get(3)?),
        expiration_date: calendar_date(row.get(4)?),
        document_type: row.get(5)?,
        user_id: row.get(6)?,
        // SQLite has no BOOLEAN; stored as INTEGER 0/1
        deleted: row.get::<_, i32>(7)? != 0,
        deleted_at: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}

const SELECT_COLS: &str = "
    documents.id, COALESCE(assets.vehicle_number, documents.vehicle_number),
    COALESCE(assets.category, documents.vehicle_type), documents.issue_date, documents.expiration_date,
    documents.document_type, documents.user_id, documents.deleted, documents.deleted_at,
    documents.created_at, documents.updated_at, documents.asset_id
";

// ── Read ─────────────────────────────────────────────────────────────────────

/// Fetch all non-deleted documents belonging to `user_id`.
pub fn get_all_documents(conn: &Connection, user_id: i32) -> Result<Vec<Document>> {
    let query = format!("SELECT {SELECT_COLS} FROM documents LEFT JOIN assets ON assets.id = documents.asset_id AND assets.user_id = documents.user_id WHERE documents.user_id = ?1 AND documents.deleted = 0");
    let mut stmt = conn.prepare(&query)?;

    let rows = stmt.query_map([user_id], map_row)?;

    let mut docs = Vec::new();
    for doc in rows {
        docs.push(doc?);
    }
    Ok(docs)
}

/// Fetch a single non-deleted document by `id`, scoped to `user_id`.
/// Returns `None` if no document is found or it belongs to a different user.
pub fn get_document_by_id(conn: &Connection, id: i32, user_id: i32) -> Result<Option<Document>> {
    let query = format!(
        "SELECT {SELECT_COLS} FROM documents LEFT JOIN assets ON assets.id = documents.asset_id AND assets.user_id = documents.user_id WHERE documents.id = ?1 AND documents.user_id = ?2 AND documents.deleted = 0"
    );
    let mut stmt = conn.prepare(&query)?;
    let mut rows = stmt.query([id, user_id])?;

    if let Some(row) = rows.next()? {
        Ok(Some(map_row(row)?))
    } else {
        Ok(None)
    }
}

// ── Stats ─────────────────────────────────────────────────────────────────────

/// Return aggregated document counts for a user:
/// - `total_documents`     — all non-deleted docs
/// - `expired_docs`        — docs whose expiration_date is in the past
/// - `expiring_this_month` — docs expiring between today and end of current month
///
/// All date arithmetic is done inside SQLite using `date()` so no external
/// date crate is required.
pub fn get_document_stats(conn: &Connection, user_id: i32) -> Result<DocumentStats> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM documents WHERE user_id = ?1 AND deleted = 0",
        [user_id],
        |row| row.get(0),
    )?;

    let expired: i64 = conn.query_row(
        "
        SELECT COUNT(*) FROM documents
        WHERE user_id = ?1
          AND deleted = 0
          AND date(expiration_date) < date('now')
        ",
        [user_id],
        |row| row.get(0),
    )?;

    // date('now', 'start of month', '+1 month', '-1 day') = last day of current month
    let expiring_this_month: i64 = conn.query_row(
        "
        SELECT COUNT(*) FROM documents
        WHERE user_id = ?1
          AND deleted = 0
          AND date(expiration_date) >= date('now')
          AND date(expiration_date) <= date('now', 'start of month', '+1 month', '-1 day')
        ",
        [user_id],
        |row| row.get(0),
    )?;

    Ok(DocumentStats {
        total_documents: total,
        expired_docs: expired,
        expiring_this_month,
    })
}

// ── Create ────────────────────────────────────────────────────────────────────

/// Insert a new document. Returns the new row's `id`.
pub fn create_document(conn: &Connection, doc: &Document) -> Result<i64> {
    conn.execute(
        "
        INSERT INTO documents
            (vehicle_number, vehicle_type, issue_date, expiration_date, document_type, user_id, asset_id)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ",
        (
            &doc.vehicle_number,
            &doc.vehicle_type,
            &doc.issue_date,
            &doc.expiration_date,
            &doc.document_type,
            &doc.user_id,
            &doc.asset_id,
        ),
    )?;

    Ok(conn.last_insert_rowid())
}

// ── Update ────────────────────────────────────────────────────────────────────

/// Update mutable fields of a document, scoped to `user_id`.
/// Returns `true` if a row was actually updated (i.e. it existed and belonged to the user).
pub fn update_document(conn: &Connection, id: i32, user_id: i32, doc: &Document) -> Result<bool> {
    let rows_affected = conn.execute(
        "
        UPDATE documents
        SET vehicle_number  = ?1,
            vehicle_type    = ?2,
            issue_date      = ?3,
            expiration_date = ?4,
            document_type   = ?5,
            asset_id        = ?8,
            updated_at      = CURRENT_TIMESTAMP
        WHERE id = ?6 AND user_id = ?7 AND deleted = 0
        ",
        (
            &doc.vehicle_number,
            &doc.vehicle_type,
            &doc.issue_date,
            &doc.expiration_date,
            &doc.document_type,
            id,
            user_id,
            &doc.asset_id,
        ),
    )?;

    Ok(rows_affected > 0)
}

// ── Delete (soft) ─────────────────────────────────────────────────────────────

/// Soft-delete a document by setting `deleted = 1` and recording `deleted_at`.
/// Scoped to `user_id` — a user cannot delete another user's document.
/// Returns `true` if a row was actually affected.
pub fn delete_document(conn: &Connection, id: i32, user_id: i32) -> Result<bool> {
    let rows_affected = conn.execute(
        "
        UPDATE documents
        SET deleted    = 1,
            deleted_at = CURRENT_TIMESTAMP,
            updated_at = CURRENT_TIMESTAMP
        WHERE id = ?1 AND user_id = ?2 AND deleted = 0
        ",
        [id, user_id],
    )?;

    Ok(rows_affected > 0)
}
