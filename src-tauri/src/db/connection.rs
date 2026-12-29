use rusqlite::{params, Connection, OpenFlags};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const DATABASE_FILE: &str = "database.sqlite";

pub struct DatabasePath(pub PathBuf);

#[derive(Debug, PartialEq)]
pub enum DatabaseOrigin {
    Electron,
    PreviousTauri,
    New,
}

/// Keep using Electron's per-user data directory after replacing the app.
/// Existing Rust-only data is copied into that directory if no Electron DB
/// exists. VACUUM INTO takes a consistent snapshot even when SQLite uses WAL.
pub fn prepare_database_path(
    data_dir: &Path,
    previous_tauri_dir: &Path,
) -> Result<(DatabasePath, DatabaseOrigin), Box<dyn Error>> {
    let electron_path = data_dir.join("docalert").join(DATABASE_FILE);
    let alternate_path = data_dir.join("DocAlert").join(DATABASE_FILE);
    let previous_tauri_path = previous_tauri_dir.join(DATABASE_FILE);

    // Windows paths are case insensitive, while older macOS installations can
    // have either spelling. Prefer the package name used by Electron.
    let existing_electron = if electron_path.is_file() {
        Some(electron_path.clone())
    } else if alternate_path.is_file() {
        Some(alternate_path)
    } else {
        None
    };
    if let Some(path) = existing_electron {
        if previous_tauri_path.is_file() && previous_tauri_path != path {
            tauri_plugin_log::log::warn!(
                "Electron and previous Tauri databases both exist; using Electron database and preserving the Tauri database separately"
            );
        }
        return Ok((DatabasePath(path), DatabaseOrigin::Electron));
    }

    let parent = electron_path
        .parent()
        .ok_or("Database path has no parent")?;
    fs::create_dir_all(parent)?;
    if previous_tauri_path.is_file() {
        let source =
            Connection::open_with_flags(&previous_tauri_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let scratch = tempfile::Builder::new()
            .prefix(".docalert-migrate-")
            .tempdir_in(parent)?;
        let snapshot = scratch.path().join(DATABASE_FILE);
        source.execute(
            "VACUUM INTO ?1",
            params![snapshot.to_string_lossy().as_ref()],
        )?;
        // hard_link creates the destination only if it is still absent. If
        // another process created it meanwhile, leave that file untouched.
        fs::hard_link(&snapshot, &electron_path)?;
        Ok((DatabasePath(electron_path), DatabaseOrigin::PreviousTauri))
    } else {
        Ok((DatabasePath(electron_path), DatabaseOrigin::New))
    }
}

pub fn get_connection(app: &AppHandle) -> Connection {
    let path = &app.state::<DatabasePath>().0;
    let conn = Connection::open(path).unwrap_or_else(|error| {
        tauri_plugin_log::log::error!("Failed to open database: {error}");
        panic!("Failed to open database: {error}");
    });
    conn.pragma_update(None, "foreign_keys", true)
        .expect("Failed to enable foreign keys");
    conn
}

#[cfg(test)]
mod tests {
    use super::{prepare_database_path, DatabaseOrigin};
    use rusqlite::Connection;
    use std::fs;

    #[test]
    fn electron_database_takes_precedence_without_overwriting_tauri_data() {
        let root = tempfile::tempdir().unwrap();
        let electron_dir = root.path().join("docalert");
        let tauri_dir = root.path().join("com.example.docalert");
        fs::create_dir_all(&electron_dir).unwrap();
        fs::create_dir_all(&tauri_dir).unwrap();
        let electron_path = electron_dir.join("database.sqlite");
        let tauri_path = tauri_dir.join("database.sqlite");
        Connection::open(&electron_path)
            .unwrap()
            .execute_batch("CREATE TABLE original (id INTEGER);")
            .unwrap();
        Connection::open(&tauri_path)
            .unwrap()
            .execute_batch("CREATE TABLE rust (id INTEGER);")
            .unwrap();

        let (path, origin) = prepare_database_path(root.path(), &tauri_dir).unwrap();
        assert_eq!(origin, DatabaseOrigin::Electron);
        assert_eq!(path.0, electron_path);
        assert!(tauri_path.exists());
        assert!(Connection::open(tauri_path)
            .unwrap()
            .prepare("SELECT * FROM rust")
            .is_ok());
    }

    #[test]
    fn existing_tauri_database_moves_to_electron_location_with_wal_contents() {
        let root = tempfile::tempdir().unwrap();
        let tauri_dir = root.path().join("com.example.docalert");
        fs::create_dir_all(&tauri_dir).unwrap();
        let tauri_path = tauri_dir.join("database.sqlite");
        let source = Connection::open(&tauri_path).unwrap();
        source.pragma_update(None, "journal_mode", "WAL").unwrap();
        source
            .execute_batch("CREATE TABLE saved (id INTEGER); INSERT INTO saved VALUES (7);")
            .unwrap();

        let (path, origin) = prepare_database_path(root.path(), &tauri_dir).unwrap();
        assert_eq!(origin, DatabaseOrigin::PreviousTauri);
        assert_eq!(path.0, root.path().join("docalert/database.sqlite"));
        let copied: i64 = Connection::open(&path.0)
            .unwrap()
            .query_row("SELECT id FROM saved", [], |row| row.get(0))
            .unwrap();
        assert_eq!(copied, 7);
        assert!(tauri_path.exists());
    }

    #[test]
    fn new_database_uses_electron_location() {
        let root = tempfile::tempdir().unwrap();
        let (path, origin) =
            prepare_database_path(root.path(), &root.path().join("tauri")).unwrap();
        assert_eq!(origin, DatabaseOrigin::New);
        assert_eq!(path.0, root.path().join("docalert/database.sqlite"));
    }
}
