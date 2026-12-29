use rusqlite::{params, Connection};
use std::error::Error;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

type MigrationResult<T> = Result<T, Box<dyn Error>>;

#[derive(PartialEq)]
enum UserSchema {
    Missing,
    Current,
    Electron,
    EarlyPrototype,
}

fn table_exists(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [name],
        |row| row.get(0),
    )
}

fn columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare(&format!("PRAGMA table_info(\"{table}\")"))?;
    let result = statement
        .query_map([], |row| row.get(1))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(result)
}

fn has_columns(columns: &[String], expected: &[&str]) -> bool {
    expected
        .iter()
        .all(|name| columns.iter().any(|column| column == name))
}

fn user_schema(conn: &Connection) -> MigrationResult<UserSchema> {
    if !table_exists(conn, "users")? {
        return Ok(UserSchema::Missing);
    }

    let names = columns(conn, "users")?;
    if has_columns(
        &names,
        &[
            "id",
            "first_name",
            "last_name",
            "email",
            "password",
            "created_at",
            "updated_at",
        ],
    ) {
        Ok(UserSchema::Current)
    } else if has_columns(
        &names,
        &[
            "id",
            "firstName",
            "lastName",
            "email",
            "password",
            "createdAt",
            "updatedAt",
        ],
    ) {
        Ok(UserSchema::Electron)
    } else if has_columns(&names, &["id", "name", "email"]) {
        Ok(UserSchema::EarlyPrototype)
    } else {
        Err("Unsupported users table schema; database left unchanged".into())
    }
}

fn backup_database(conn: &Connection, path: &Path) -> MigrationResult<()> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let backup_name = format!("database.pre-migration-{stamp}.sqlite");
    let backup = path.with_file_name(backup_name);
    conn.execute("VACUUM INTO ?1", params![backup.to_string_lossy().as_ref()])?;
    tauri_plugin_log::log::info!(
        "Saved pre-migration database backup at {}",
        backup.display()
    );
    Ok(())
}

/// Upgrade known database layouts before any commands access them. A disk-backed
/// legacy database is backed up first. All schema and data changes are atomic.
pub fn migrate(conn: &mut Connection) -> MigrationResult<()> {
    let schema = user_schema(conn)?;
    let has_pucs = table_exists(conn, "pucs")?;
    let has_documents = table_exists(conn, "documents")?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > 3 {
        return Err("Database version is newer than this application supports".into());
    }
    let should_copy_pucs = if has_pucs && version == 0 {
        let pucs_count: i64 = conn.query_row("SELECT COUNT(*) FROM pucs", [], |row| row.get(0))?;
        let documents_count: i64 = if has_documents {
            conn.query_row("SELECT COUNT(*) FROM documents", [], |row| row.get(0))?
        } else {
            0
        };
        if pucs_count > 0 && documents_count > 0 {
            return Err(
                "Both legacy and current document tables contain data; database left unchanged"
                    .into(),
            );
        }
        pucs_count > 0
    } else {
        false
    };

    if matches!(schema, UserSchema::Electron | UserSchema::EarlyPrototype)
        || should_copy_pucs
        || (version < 3
            && has_documents
            && conn.query_row("SELECT COUNT(*) FROM documents", [], |row| {
                row.get::<_, i64>(0)
            })? > 0)
    {
        if let Some(path) = conn.path().filter(|path| !path.is_empty()) {
            backup_database(conn, Path::new(path))?;
        }
    }

    // Rebuilding users requires foreign keys to be disabled until the new table
    // has the original name. Restore the original setting on success or failure.
    let previous_foreign_keys: i64 =
        conn.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
    if matches!(schema, UserSchema::Electron | UserSchema::EarlyPrototype) {
        conn.pragma_update(None, "foreign_keys", 0)?;
    }

    let result = (|| -> MigrationResult<()> {
        let tx = conn.transaction()?;

        if matches!(schema, UserSchema::Electron | UserSchema::EarlyPrototype) {
            tx.execute_batch(
                "CREATE TABLE users_migrated (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    first_name TEXT NOT NULL,
                    last_name TEXT NOT NULL,
                    email TEXT NOT NULL UNIQUE,
                    password TEXT NOT NULL,
                    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
                );",
            )?;
            if schema == UserSchema::Electron {
                tx.execute_batch(
                    "INSERT INTO users_migrated (id, first_name, last_name, email, password, created_at, updated_at)
                     SELECT id, firstName, lastName, email, password, createdAt, updatedAt FROM users;",
                )?;
            } else {
                // This early prototype had no passwords or timestamps. Preserve
                // its users, but an existing account needs a password reset.
                tx.execute_batch(
                    "INSERT INTO users_migrated (id, first_name, last_name, email, password)
                     SELECT id, name, '', email, '' FROM users;",
                )?;
            }
            tx.execute_batch("DROP TABLE users; ALTER TABLE users_migrated RENAME TO users;")?;
        } else if schema == UserSchema::Missing {
            tx.execute_batch(
                "CREATE TABLE users (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    first_name TEXT NOT NULL,
                    last_name TEXT NOT NULL,
                    email TEXT NOT NULL UNIQUE,
                    password TEXT NOT NULL,
                    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
                );",
            )?;
        }

        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS documents (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                vehicle_number TEXT NOT NULL,
                vehicle_type TEXT NOT NULL,
                issue_date TEXT NOT NULL,
                expiration_date TEXT NOT NULL,
                document_type TEXT,
                user_id INTEGER NOT NULL REFERENCES users(id),
                deleted INTEGER NOT NULL DEFAULT 0,
                deleted_at TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            );",
        )?;

        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS reminder_log (
                user_id INTEGER NOT NULL,
                document_id INTEGER NOT NULL,
                reminded_on TEXT NOT NULL,
                PRIMARY KEY (user_id, document_id, reminded_on)
            );",
        )?;

        if should_copy_pucs {
            let fields = columns(&tx, "pucs")?;
            if !has_columns(
                &fields,
                &[
                    "id",
                    "vehicleNumber",
                    "vehicleType",
                    "issueDate",
                    "expirationDate",
                    "documentType",
                    "userId",
                    "createdAt",
                    "updatedAt",
                ],
            ) {
                return Err("Unsupported pucs table schema; database left unchanged".into());
            }
            let deleted = if fields.iter().any(|field| field == "deleted") {
                "deleted"
            } else {
                "0"
            };
            let deleted_at = if fields.iter().any(|field| field == "deletedAt") {
                "deletedAt"
            } else {
                "NULL"
            };
            tx.execute_batch(&format!(
                "INSERT INTO documents (id, vehicle_number, vehicle_type, issue_date, expiration_date,
                    document_type, user_id, deleted, deleted_at, created_at, updated_at)
                 SELECT id, vehicleNumber, vehicleType, issueDate, expirationDate,
                    documentType, userId, {deleted}, {deleted_at}, createdAt, updatedAt FROM pucs;"
            ))?;
        }

        if version < 3 {
            tx.execute_batch("CREATE TABLE assets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL REFERENCES users(id),
                kind TEXT NOT NULL DEFAULT 'vehicle',
                vehicle_number TEXT NOT NULL,
                normalized_number TEXT NOT NULL,
                category TEXT,
                purchase_date TEXT,
                age_override INTEGER CHECK(age_override IS NULL OR age_override >= 0),
                location TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
                UNIQUE(user_id, normalized_number)
            );
            CREATE TABLE dropdown_options (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL REFERENCES users(id),
                kind TEXT NOT NULL CHECK(kind IN ('category', 'location', 'document_type')),
                label TEXT NOT NULL,
                UNIQUE(user_id, kind, label COLLATE NOCASE)
            );
            ALTER TABLE documents ADD COLUMN asset_id INTEGER REFERENCES assets(id) ON DELETE RESTRICT;
            CREATE INDEX documents_asset_id_idx ON documents(asset_id);
            CREATE TRIGGER documents_asset_owner_insert BEFORE INSERT ON documents
            WHEN NEW.asset_id IS NOT NULL AND NOT EXISTS
              (SELECT 1 FROM assets WHERE id = NEW.asset_id AND user_id = NEW.user_id)
            BEGIN SELECT RAISE(ABORT, 'Asset does not belong to document owner'); END;
            CREATE TRIGGER documents_asset_owner_update BEFORE UPDATE OF asset_id, user_id ON documents
            WHEN NEW.asset_id IS NOT NULL AND NOT EXISTS
              (SELECT 1 FROM assets WHERE id = NEW.asset_id AND user_id = NEW.user_id)
            BEGIN SELECT RAISE(ABORT, 'Asset does not belong to document owner'); END;
            INSERT INTO dropdown_options(user_id, kind, label)
              SELECT id, 'location', 'Chickhli' FROM users;
            INSERT INTO dropdown_options(user_id, kind, label)
              SELECT id, 'location', 'Songadh' FROM users;
            INSERT OR IGNORE INTO dropdown_options(user_id, kind, label)
              SELECT user_id, 'document_type', trim(document_type) FROM documents
              WHERE document_type IS NOT NULL AND trim(document_type) <> '' GROUP BY user_id, lower(trim(document_type));
            INSERT OR IGNORE INTO dropdown_options(user_id, kind, label)
              SELECT user_id, 'category', trim(vehicle_type) FROM documents
              WHERE trim(vehicle_type) <> '' GROUP BY user_id, lower(trim(vehicle_type));
            INSERT INTO assets(user_id, vehicle_number, normalized_number, category)
              SELECT user_id, MIN(trim(vehicle_number)),
                     upper(replace(replace(trim(vehicle_number), ' ', ''), '-', '')),
                     MIN(trim(vehicle_type))
              FROM documents
              WHERE trim(vehicle_number) <> ''
              GROUP BY user_id, upper(replace(replace(trim(vehicle_number), ' ', ''), '-', ''))
              HAVING COUNT(DISTINCT lower(trim(vehicle_type))) = 1
                 AND SUM(CASE WHEN trim(vehicle_type) = '' THEN 1 ELSE 0 END) = 0;
            UPDATE documents SET asset_id = (
                SELECT id FROM assets WHERE assets.user_id = documents.user_id
                  AND assets.normalized_number = upper(replace(replace(trim(documents.vehicle_number), ' ', ''), '-', ''))
              ) WHERE asset_id IS NULL;
            ")?;
        }

        let has_violations = tx.prepare("PRAGMA foreign_key_check")?.exists([])?;
        if has_violations {
            return Err(
                "Database has broken document ownership references; database left unchanged".into(),
            );
        }
        tx.pragma_update(None, "user_version", 3)?;
        tx.commit()?;
        Ok(())
    })();

    conn.pragma_update(None, "foreign_keys", previous_foreign_keys)?;
    result
}

#[cfg(test)]
mod tests {
    use super::{columns, migrate};
    use rusqlite::Connection;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn asset_migration_groups_consistent_plates_and_preserves_conflicts() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        conn.execute_batch("INSERT INTO users(id, first_name, last_name, email, password) VALUES
            (1, 'A', 'B', 'a@test', 'hash'), (2, 'C', 'D', 'b@test', 'hash');
            INSERT INTO documents(id, vehicle_number, vehicle_type, issue_date, expiration_date, document_type, user_id) VALUES
            (1, 'GJ-01 AB 1234', 'Truck', '2025-01-01', '2027-01-01', 'RC', 1),
            (2, 'gj01ab1234', 'truck', '2025-01-01', '2027-01-01', 'Insurance', 1),
            (3, 'XX-1', 'Car', '2025-01-01', '2027-01-01', NULL, 1),
            (4, 'XX1', 'Bike', '2025-01-01', '2027-01-01', NULL, 1),
            (5, 'GJ01AB1234', 'Truck', '2025-01-01', '2027-01-01', NULL, 2);
            PRAGMA user_version = 2;
            DROP TRIGGER documents_asset_owner_insert;
            DROP TRIGGER documents_asset_owner_update;
            DROP INDEX documents_asset_id_idx;
            DROP TABLE dropdown_options;
            UPDATE documents SET asset_id = NULL;
            DROP TABLE assets;").unwrap();
        // Recreate the v2 document layout before testing the upgrade.
        conn.execute_batch("ALTER TABLE documents DROP COLUMN asset_id;")
            .unwrap();
        migrate(&mut conn).unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM assets", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 2);
        let linked: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM documents WHERE asset_id IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(linked, 3);
        let unknown: i64 = conn.query_row("SELECT COUNT(*) FROM assets WHERE purchase_date IS NOT NULL OR age_override IS NOT NULL OR location IS NOT NULL", [], |row| row.get(0)).unwrap();
        assert_eq!(unknown, 0);
        migrate(&mut conn).unwrap();
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM assets", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            2
        );
    }

    #[test]
    fn disk_migration_creates_a_backup_of_the_old_schema() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("docalert-migration-{}-{stamp}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("database.sqlite");
        let mut conn = Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT NOT NULL UNIQUE);
             INSERT INTO users VALUES (3, 'Saved User', 'saved@example.test');",
        )
        .unwrap();

        migrate(&mut conn).unwrap();

        let backups: Vec<_> = fs::read_dir(&directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("database.pre-migration-")
            })
            .collect();
        assert_eq!(backups.len(), 1);
        let backup = Connection::open(&backups[0]).unwrap();
        assert!(columns(&backup, "users")
            .unwrap()
            .contains(&"name".to_owned()));
        let saved_id: i64 = conn
            .query_row(
                "SELECT id FROM users WHERE email = 'saved@example.test'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(saved_id, 3);
        drop(backup);
        drop(conn);
        fs::remove_dir_all(directory).unwrap();
    }
}
