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
