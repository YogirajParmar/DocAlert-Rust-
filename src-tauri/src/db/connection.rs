use std::path::PathBuf;

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

pub fn get_connection(app: &AppHandle) -> Connection {
    // let mut path: PathBuf = app.path().app_data_dir().unwrap();
    let mut path: PathBuf = std::env::current_dir().unwrap();

    std::fs::create_dir_all(&path).unwrap();

    path.push("database.sqlite");

    Connection::open(path).expect("Failed to open DB")
}