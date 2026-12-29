use crate::db::migrations::migrate;
use crate::models::document::Document;
use crate::repositories::document_repo;
use rusqlite::Connection;

#[test]
fn home_documents_and_stats_are_scoped_to_the_owner() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    conn.execute_batch(
        "INSERT INTO users (id, first_name, last_name, email, password) VALUES
         (1, 'One', 'User', 'one@example.test', 'hash'),
         (2, 'Two', 'User', 'two@example.test', 'hash');",
    )
    .unwrap();

    let document = Document {
        id: None,
        asset_id: None,
        vehicle_number: "AB-12-CD-3456".into(),
        vehicle_type: "car".into(),
        issue_date: "2025-01-01".into(),
        expiration_date: "2027-01-01".into(),
        document_type: Some("insurance".into()),
        user_id: 1,
        deleted: false,
        deleted_at: None,
        created_at: None,
        updated_at: None,
    };
    let id = document_repo::create_document(&conn, &document).unwrap() as i32;

    assert_eq!(document_repo::get_all_documents(&conn, 1).unwrap().len(), 1);
    assert!(document_repo::get_all_documents(&conn, 2)
        .unwrap()
        .is_empty());
    assert_eq!(
        document_repo::get_document_stats(&conn, 1)
            .unwrap()
            .total_documents,
        1
    );
    assert_eq!(
        document_repo::get_document_stats(&conn, 2)
            .unwrap()
            .total_documents,
        0
    );
    assert!(!document_repo::update_document(&conn, id, 2, &document).unwrap());
    assert!(!document_repo::delete_document(&conn, id, 2).unwrap());
    assert!(document_repo::update_document(&conn, id, 1, &document).unwrap());
    assert!(document_repo::delete_document(&conn, id, 1).unwrap());
    assert!(document_repo::get_all_documents(&conn, 1)
        .unwrap()
        .is_empty());
    assert_eq!(
        document_repo::get_document_stats(&conn, 1)
            .unwrap()
            .total_documents,
        0
    );
}

#[test]
fn legacy_electron_dates_are_read_as_calendar_dates() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    conn.execute_batch(
        "INSERT INTO users (id, first_name, last_name, email, password)
         VALUES (1, 'Legacy', 'User', 'legacy@example.test', 'hash');
         INSERT INTO documents (id, vehicle_number, vehicle_type, issue_date, expiration_date, user_id)
         VALUES (1, 'GJ12BV4536', 'Car',
                 '2025-09-21 00:00:00.000 +00:00',
                 '2026-03-12 00:00:00.000 +00:00', 1);",
    )
    .unwrap();

    let document = document_repo::get_document_by_id(&conn, 1, 1)
        .unwrap()
        .unwrap();
    assert_eq!(document.issue_date, "2025-09-21");
    assert_eq!(document.expiration_date, "2026-03-12");

    let stored: String = conn
        .query_row("SELECT issue_date FROM documents WHERE id = 1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(stored, "2025-09-21 00:00:00.000 +00:00");
}
