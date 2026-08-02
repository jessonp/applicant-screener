mod claude;
mod commands;
mod db;
mod fs_layout;
mod models;
mod pdf;
mod state;

use state::AppState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data dir");

            let db_path = app_data_dir.join("resume_scanner.db");
            let conn = db::open_and_migrate(&db_path).expect("failed to open/migrate database");

            app.manage(AppState {
                db: Mutex::new(conn),
                http_client: reqwest::Client::new(),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::hiring_rounds::create_hiring_round,
            commands::hiring_rounds::list_hiring_rounds,
            commands::hiring_rounds::get_hiring_round,
            commands::hiring_rounds::update_hiring_round,
            commands::hiring_rounds::delete_hiring_round,
            commands::scan::pick_resume_folder,
            commands::scan::pick_resume_files,
            commands::scan::scan_resumes,
            commands::scan::scan_resume_files,
            commands::candidates::list_candidates,
            commands::candidates::delete_candidate,
            commands::settings::save_api_key,
            commands::settings::get_api_key_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
