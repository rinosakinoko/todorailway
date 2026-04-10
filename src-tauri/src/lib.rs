use std::sync::{Arc, RwLock};

/// tauri::Appと、TodorailwayAppを区別するために、前者はapp,後者はtdrと略すことにする。
use tauri::{AppHandle, Emitter, Manager};

use todorailway_app::logic::actor::setup_actor;
use todorailway_contracts::{ApiError, DatabaseInitStatus, PendingTaskCompletionStatus};

mod api;
mod database;
use database::TauriStore;

use crate::database::init_database;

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

            // 2. AppActorを起動する

            // 2.1. AppActorのセットアップ
            let store = TauriStore::new(app_dir.clone()).map_err(|e| e.to_string())?;
            let comp_notif = create_comp_notif(app.handle().clone());
            let (actor, handle) = setup_actor(store, comp_notif);

            // 2.2. データベースの初期化
            app.manage(DbInitState {
                status: Arc::new(RwLock::new(DatabaseInitStatus::Initializing)),
            });
            let app_handle = app.handle().clone();
            let state = app.state::<DbInitState>().status.clone();
            tauri::async_runtime::spawn(async move {
                let db_init_result = init_database(&app_dir).await;
                match state.write() {
                    Ok(mut guard) => match db_init_result {
                        Ok(()) => {
                            // emitは書き換えてから呼び出す。
                            *guard = DatabaseInitStatus::Ready;
                            let _ = app_handle.emit("db:ready", ());
                        }
                        Err(e) => {
                            *guard = DatabaseInitStatus::Failed { error: e.clone() };
                            eprintln!("Failed to initialize database: {:?}", e);
                            let _ = app_handle.emit("db:error", e.clone());
                        }
                    },
                    Err(poisoned) => {
                        let mut guard = poisoned.into_inner();
                        let error = ApiError::Internal {
                            message:
                                "データベースの初期化中にエラーが発生しました。再起動してください。"
                                    .to_string(),
                            details: None,
                        };
                        *guard = DatabaseInitStatus::Failed {
                            error: error.clone(),
                        };
                        eprintln!("RwLockのロックに失敗しました。再起動してください。");
                        let _ = app_handle.emit("db:error", error);
                    }
                }
            });
            // 2.3. AppActorを非同期タスクとして起動する
            tauri::async_runtime::spawn(async move {
                //  app.state::<DbInitState>().status.read()
                actor.run().await;
            });

            // 2.4. AppActorHandleをtauri::Appの状態として管理する
            // stateに関するドキュメント: https://tauri.app/develop/state-management
            app.manage(handle); // リモコンを共有

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            // コマンドの登録漏れが多いので気をつけよう。
            api::get_operation_info,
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

pub(crate) struct DbInitState {
    status: Arc<RwLock<DatabaseInitStatus>>,
}
