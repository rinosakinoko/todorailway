// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use tauri::Manager;

use crate::{
    engine::{setup_engine, StoreCfg},
    error::BackendError,
    log::init_log_to_dir,
};

mod commands;
mod engine;
mod error;
mod log;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = app
                .get_webview_window("main")
                .expect("no main window")
                .set_focus();
        }));
    }

    builder
        .setup(|app| {
            let app_dir_path = app
                .path()
                .app_data_dir()
                .map_err(|e| BackendError::Setup(Box::new(e)))?;

            //  ログの初期化
            let traceing_guard =
                init_log_to_dir(app_dir_path.join("logs"), "todorailway.log".to_string());
            app.manage(traceing_guard);
            // ガードをアプリの状態として管理して、アプリのライフタイムに合わせてログファイルがクローズされるようにする。set_upクロージャ終了後にdropされないようにapp.manageとして保存しているってわけさ。

            // todo: panic_hookもここにいれるべき

            let engine_handler = setup_engine(StoreCfg::OnDisk {
                app_dir_path,
                db_file_name: "todorailway.db3".to_string(),
            })?;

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
            commands::apply_edit_command,
            commands::apply_operation_command,
            commands::get_operation_info,
            commands::apply_schedule_database_command,
            commands::apply_template_schedule_database_command,
            commands::apply_template_train_path_database_command,
            commands::apply_draft_schedule_database_command,
            commands::apply_draft_template_schedule_database_command,
            commands::apply_draft_template_train_path_database_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
