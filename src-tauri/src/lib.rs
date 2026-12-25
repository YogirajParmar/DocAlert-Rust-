mod commands;
mod db;
mod models;
mod repositories;
mod session;
#[cfg(test)]
mod tests;

use commands::auth_commands::{change_password, get_current_user, login, logout, signup};
use commands::csv_commands::{export_documents_csv, import_documents_csv, save_documents_csv};
use commands::doc_commands::{
    create_document, delete_document, get_all_documents, get_document, get_document_stats,
    update_document,
};
use commands::reminder_commands::send_due_reminders;
#[cfg(desktop)]
use commands::update_commands::{check_for_update, install_update};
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

            #[cfg(desktop)]
            app.handle()
                .plugin(tauri_plugin_updater::Builder::new().build())?;

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            // auth
            login,
            signup,
            get_current_user,
            logout,
            change_password,
            // documents
            get_all_documents,
            get_document,
            create_document,
            update_document,
            delete_document,
            get_document_stats,
            export_documents_csv,
            save_documents_csv,
            import_documents_csv,
            send_due_reminders,
            #[cfg(desktop)]
            check_for_update,
            #[cfg(desktop)]
            install_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
