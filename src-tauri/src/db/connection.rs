use rusqlite::Connection;
use tauri::{AppHandle, Manager};

pub fn get_connection(app: &AppHandle) -> Connection {
    let mut path = app.path().app_data_dir().expect("Failed to resolve app data directory");

    std::fs::create_dir_all(&path).expect("Failed to create app data directory");

    path.push("database.sqlite");

    Connection::open(path).expect("Failed to open DB")
}
