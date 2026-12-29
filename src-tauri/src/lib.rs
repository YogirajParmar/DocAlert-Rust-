mod commands;
mod db;
mod models;
mod repositories;
mod session;
#[cfg(windows)]
mod taskbar_badge;
#[cfg(test)]
mod tests;

use commands::asset_commands::{
    create_asset, create_dropdown_option, delete_asset, list_assets, list_dropdown_options,
    update_asset,
};
use commands::auth_commands::{
    change_password, get_current_user, login, logout, signup, update_profile,
};
use commands::csv_commands::{export_documents_csv, import_documents_csv, save_documents_csv};
use commands::doc_commands::{
    create_document, delete_document, get_all_documents, get_document, get_document_stats,
    update_document,
};
use commands::reminder_commands::send_due_reminders;
#[cfg(desktop)]
use commands::update_commands::{check_for_update, install_update};
use db::connection::{prepare_database_path, DatabasePath};
use db::migrations::migrate;
use session::Session;
use tauri::Manager;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Session::default())
        .plugin(
            tauri_plugin_log::Builder::new()
                .clear_targets()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir {
                        file_name: Some("docalert".into()),
                    }),
                ])
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .max_file_size(5_000_000)
                .rotation_strategy(RotationStrategy::KeepSome(6))
                .build(),
        )
        .setup(|app| {
            let (database_path, origin) =
                prepare_database_path(&app.path().data_dir()?, &app.path().app_data_dir()?)
                    .map_err(|error| {
                        tauri_plugin_log::log::error!("Database path preparation failed: {error}");
                        error
                    })?;
            tauri_plugin_log::log::info!(
                "Opening {:?} database at {}",
                origin,
                database_path.0.display()
            );
            let mut conn = rusqlite::Connection::open(&database_path.0)?;
            if let Err(error) = migrate(&mut conn) {
                tauri_plugin_log::log::error!("Database migration failed: {error}");
                return Err(error);
            }
            tauri_plugin_log::log::info!("Database ready");
            app.manage(DatabasePath(database_path.0));

            #[cfg(windows)]
            if let Err(error) = taskbar_badge::set_count(app.handle(), 0) {
                tauri_plugin_log::log::warn!("Taskbar badge initialization failed: {error}");
            }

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
            update_profile,
            logout,
            change_password,
            create_asset,
            update_asset,
            delete_asset,
            list_assets,
            list_dropdown_options,
            create_dropdown_option,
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
