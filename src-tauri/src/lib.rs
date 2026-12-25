mod commands;
mod db;
mod models;
mod repositories;
mod session;
#[cfg(test)]
mod tests;

use commands::auth_commands::{get_current_user, login, logout, signup};
use commands::doc_commands::{
    create_document, delete_document, get_all_documents, get_document, get_document_stats,
    update_document,
};
use db::connection::get_connection;
use db::migrations::migrate;
use session::Session;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Session::default())
        .setup(|app| {
            // Database connection
            let mut conn = get_connection(&app.handle());

            // Migrations
            migrate(&mut conn)?;

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            // auth
            login,
            signup,
            get_current_user,
            logout,
            // documents
            get_all_documents,
            get_document,
            create_document,
            update_document,
            delete_document,
            get_document_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
