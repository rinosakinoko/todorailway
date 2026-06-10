// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use tauri::Manager;

use crate::{
    engine::{setup_engine, AppDirInfo},
    error::BackendError,
    log::init_log_to_dir,
};

mod commands;
mod engine;
mod error;
mod log;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir_info = AppDirInfo {
                app_dir_path: app
                    .path()
                    .app_data_dir()
                    .map_err(|e| BackendError::Setup(Box::new(e)))?,
                db_file_name: "todorailway.db3".to_string(),
            };

            //  ログの初期化
            let traceing_guard = init_log_to_dir(
                dir_info.app_dir_path.join("logs"),
                "todorailway.log".to_string(),
            );
            app.manage(traceing_guard);
            // ガードをアプリの状態として管理して、アプリのライフタイムに合わせてログファイルがクローズされるようにする。set_upクロージャ終了後にdropされないようにapp.manageとして保存しているってわけさ。

            // todo: panic_hookもここにいれるべき

            let engine_handler = setup_engine(dir_info)?;

            app.manage(engine_handler);

            tracing::info!(event = "todorailway.started");

            Ok(())
        })
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                tracing::info!(event = "todorailway.closing");
            }
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            commands::apply_dispatch_command,
            commands::apply_operation_command,
            commands::get_operation_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
