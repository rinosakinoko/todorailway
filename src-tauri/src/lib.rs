use std::fs;

/// tauri::Appと、TodorailwayAppを区別するために、前者はapp,後者はtdrと略すことにする。
use tauri::{AppHandle, Emitter, Manager};

use todorailway_app::setup_actor;
use todorailway_contracts::{ApiError, DatabaseInitStatus, PendingTaskCompletionStatus};

mod api;
mod database;
use database::TauriStore;
use tokio::sync::watch;

use crate::database::init_database;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            println!("App setup started.");
            // appは、tauri::App型のインスタンス
            // このsetupメソッドに渡されたクロージャの処理は、アプリ起動時に毎回実行される！

            // 1. アプリが使用するデータディレクトリのパスを取得
            // app_data_dir はアプリ固有の設定やDBを置くのに最適な場所
            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|err| format!("Could not get app data dir: {}", err))?;

            let db_file_name = "todorailway.db3";

            // データディレクトリが存在しない場合は作成する
            if !app_dir.exists() {
                fs::create_dir_all(&app_dir)?;
            }

            // 2. AppActorを起動する

            // 2.1. AppActorのセットアップ
            let store =
                TauriStore::new(app_dir.clone(), db_file_name).map_err(|e| e.to_string())?;
            let comp_notif = create_comp_notif(app.handle().clone());
            let (actor, handle) = setup_actor(store, comp_notif);

            // 2.2. データベースの初期化
            app.manage(DbInitState::new());
            let db_init_tx = app.state::<DbInitState>().tx.clone();
            tauri::async_runtime::spawn(async move {
                let db_init_result = init_database(app_dir.join(db_file_name)).await;
                match db_init_result {
                    Ok(()) => {
                        db_init_tx.send_replace(DatabaseInitStatus::Ready);
                    }
                    Err(e) => {
                        db_init_tx.send_replace(DatabaseInitStatus::Failed { error: e.clone() });
                        eprintln!("Failed to initialize database: {:?}", e);
                    }
                };
            });
            // 2.3. AppActorを非同期タスクとして起動する
            let db_init_rx = app.state::<DbInitState>().rx.clone();
            tauri::async_runtime::spawn(async move {
                match wait_for_db_ready(db_init_rx).await {
                    Ok(()) => actor.run().await,
                    Err(e) => {
                        eprintln!("Actor start aborted: {:?}", e);
                    }
                }
            });

            // 2.4. AppActorHandleをtauri::Appの状態として管理する
            // stateに関するドキュメント: https://tauri.app/develop/state-management
            app.manage(handle); // リモコンを共有
            println!("App setup completed.非同期の奴らは知りません。");
            Ok(())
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

fn create_comp_notif(
    app_handle: AppHandle,
) -> impl Fn(PendingTaskCompletionStatus) + Send + 'static {
    move |status| {
        // これが失敗するのはフロントが死んでいる時のみ。だからエラーは握りつぶして大丈夫。
        let _ = app_handle.emit("pending_task_completed", status);
    }
}
async fn wait_for_db_ready(
    mut rx: tokio::sync::watch::Receiver<DatabaseInitStatus>,
) -> Result<(), ApiError> {
    loop {
        let status = rx.borrow().clone();
        match status {
            DatabaseInitStatus::Ready => return Ok(()),
            DatabaseInitStatus::Failed { error } => return Err(error),
            DatabaseInitStatus::Initializing => {
                // データベースの初期化が完了するまで待機
                if rx.changed().await.is_err() {
                    return Err(ApiError::Internal {
                        message: "データベースの初期化状態の監視に失敗しました。".to_string(),
                        details: None,
                    });
                }
            }
        }
    }
}

pub(crate) struct DbInitState {
    tx: watch::Sender<DatabaseInitStatus>,
    rx: watch::Receiver<DatabaseInitStatus>,
}
impl DbInitState {
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(DatabaseInitStatus::Initializing);
        Self { tx, rx }
    }
}
