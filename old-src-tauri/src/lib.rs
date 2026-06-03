use std::{
    fs::{self},
    path::PathBuf,
};

/// tauri::Appと、TodorailwayAppを区別するために、前者はapp,後者はtdrと略すことにする。
use tauri::Manager;

mod api;
mod database;
mod engine;
mod setups;

use crate::setups::{
    app_actor::{run_app_actor_async, setup_app_actor},
    database::{init_db, DbInitState},
    log::init_log_to_dir,
    panic_hook::install_panic_hook,
};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // appは、tauri::App型のインスタンス
            // このsetupメソッドに渡されたクロージャの処理は、アプリ起動時に毎回実行される！

            // 1. アプリが使用するデータディレクトリのパスを取得
            // app_data_dir はアプリ固有の設定やDBを置くのに最適な場所

            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|err| format!("Could not get app data dir: {}", err))?;
            // データディレクトリが存在しない場合は作成する
            if !app_dir.exists() {
                fs::create_dir_all(&app_dir)?;
            }
            let app_data_path = AppDataPath {
                app_dir,
                db_file_name: "todorailway.db3".to_string(),
                log_dir_name: "logs".to_string(),
                log_file_name: "todorailway.log".to_string(),
            };

            // 2. ログの初期化
            let traceing_guard =
                init_log_to_dir(app_data_path.log_dir(), app_data_path.log_file_name());
            app.manage(traceing_guard);
            // ガードをアプリの状態として管理して、アプリのライフタイムに合わせてログファイルがクローズされるようにする。set_upクロージャ終了後にdropされないようにapp.manageとして保存しているってわけさ。
            // 3. AppActorを起動する

            install_panic_hook();

            let (actor, handle) = setup_app_actor(
                app.handle().clone(),
                app_data_path.app_dir(),
                app_data_path.db_file_name(),
            )?;

            app.manage(DbInitState::new());
            let db_init_tx = app.state::<DbInitState>().tx.clone();
            init_db(app_data_path.db_file(), db_init_tx);

            let db_init_rx = app.state::<DbInitState>().rx.clone();
            run_app_actor_async(actor, db_init_rx);

            app.manage(handle); // リモコンを共有
            tracing::info!("App setup completed successfully");

            Ok(())
        })
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                tracing::info!("==**==**== App is closing ==**==**==");
            }
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            // コマンドの登録漏れが多いので気をつけよう。
            api::get_operation_info,
            api::get_pending_tasks_info,
            api::action_from_form,
            api::check_job_completion,
            api::get_database_init_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

struct AppDataPath {
    app_dir: PathBuf,
    db_file_name: String,
    log_dir_name: String,
    log_file_name: String,
}

impl AppDataPath {
    fn app_dir(&self) -> PathBuf {
        self.app_dir.clone()
    }

    fn db_file(&self) -> PathBuf {
        self.app_dir.join(&self.db_file_name)
    }

    fn log_dir(&self) -> PathBuf {
        self.app_dir.join(&self.log_dir_name)
    }

    fn db_file_name(&self) -> String {
        self.db_file_name.clone()
    }

    fn log_file_name(&self) -> String {
        self.log_file_name.clone()
    }
}
