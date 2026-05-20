// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use std::sync::Arc;

use tauri::Manager;
use tokio::sync::Mutex;

use crate::{
    engine::{setup_engine, AppDirInfo},
    error::TauriError,
};

mod commands;
mod engine;
mod error;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir_info = AppDirInfo {
                app_dir_path: app.path().app_data_dir().map_err(|err| TauriError::Setup {
                    details: format!("Couldn't get app data dir. :{err}"),
                })?,
                db_file_name: "todorailway.db3".to_string(),
            };

            let engine_handler = setup_engine(dir_info);

            app.manage(engine_handler);

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
