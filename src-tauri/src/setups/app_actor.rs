use std::path::PathBuf;

use tauri::{AppHandle, Emitter};
use todorailway_app::{setup_actor, AppActor, AppActorHandle};
use todorailway_contracts::{ApiError, DatabaseInitStatus, PendingTaskCompletionStatus};

use crate::database::TauriStore;

pub(crate) fn setup_app_actor(
    app_handle: AppHandle,
    app_dir_path: PathBuf,
    db_file_name: String,
) -> Result<(AppActor, AppActorHandle), String> {
    // 3.1. AppActorのセットアップ
    let store = TauriStore::new(app_dir_path, db_file_name).map_err(|e| e.to_string())?;
    let comp_notif = create_comp_notif(app_handle);
    Ok(setup_actor(store, comp_notif))
}

fn create_comp_notif(
    app_handle: AppHandle,
) -> impl Fn(PendingTaskCompletionStatus) + Send + 'static {
    move |status| {
        // これが失敗するのはフロントが死んでいる時のみ。だからエラーは握りつぶして大丈夫。
        let _ = app_handle.emit("pending_task_completed", status);
    }
}

pub(crate) fn run_app_actor_async(
    actor: AppActor,
    db_init_rx: tokio::sync::watch::Receiver<DatabaseInitStatus>,
) {
    tauri::async_runtime::spawn(async move {
        match wait_for_db_ready(db_init_rx).await {
            Ok(()) => actor.run().await,
            Err(e) => {
                tracing::error!(
                    "Database initialization failed, AppActor will not run: {:?}",
                    e
                );
            }
        }
    });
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
