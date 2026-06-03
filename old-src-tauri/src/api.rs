use std::time::Duration;

use tauri::State;
use todorailway_app::{AppActorHandle, AppMsg};
use todorailway_contracts::{
    ActionExecutionStatus, ActionForm, ApiError, DatabaseInitStatus, OperationInfo,
    PendingTaskCompletionStatus, TaskInfo,
};
use tokio::{sync::oneshot, time::timeout};
use uuid::Uuid;

use crate::DbInitState;

#[tauri::command]
pub async fn get_operation_info(
    actor: State<'_, AppActorHandle>, /* 実行時にtauri側が勝手に注入してくれる */
) -> Result<OperationInfo, ApiError> {
    let (reply_tx, reply_rx) = oneshot::channel();

    send_msg_to_actor(actor, AppMsg::GetOperationInfo { reply_tx }, reply_rx, 5).await
}

#[tauri::command]
pub async fn get_pending_tasks_info(
    actor: State<'_, AppActorHandle>,
) -> Result<Vec<TaskInfo>, ApiError> {
    let (reply_tx, reply_rx) = oneshot::channel();

    send_msg_to_actor(actor, AppMsg::GetPendingTasksInfo { reply_tx }, reply_rx, 5).await
}

#[tauri::command]
pub async fn action_from_form(
    actor: State<'_, AppActorHandle>,
    form: ActionForm,
) -> Result<ActionExecutionStatus, ApiError> {
    let (reply_tx, reply_rx) = oneshot::channel();

    send_msg_to_actor(actor, AppMsg::Action { form, reply_tx }, reply_rx, 10).await
}

#[tauri::command]
pub async fn check_job_completion(
    actor: State<'_, AppActorHandle>,
    job_id: String,
) -> Result<PendingTaskCompletionStatus, ApiError> {
    let job_id = Uuid::parse_str(&job_id).map_err(|_| ApiError::Internal {
        message: "無効なジョブIDです。".to_string(),
        details: None,
    })?;

    let (reply_tx, reply_rx) = oneshot::channel();

    send_msg_to_actor(
        actor,
        AppMsg::CheckJobCompletion { job_id, reply_tx },
        reply_rx,
        5,
    )
    .await
}

async fn send_msg_to_actor<T>(
    actor: State<'_, AppActorHandle>,
    msg: AppMsg,

    reply_rx: oneshot::Receiver<Result<T, ApiError>>,
    timeout_duration_secs: u64,
) -> Result<T, ApiError> {
    actor.send(msg).await.map_err(|_| {
        internal_error("Actorへ送信できませんでした。Actorが停止している可能性があります。")
    })?;

    timeout(Duration::from_secs(timeout_duration_secs), reply_rx)
        .await
        .map_err(|_| internal_error("Actorからの応答が一定時間内に届きませんでした。"))?
        .map_err(|_| internal_error("Actorからの応答チャンネルが切断されました。"))?
}

fn internal_error(msg: impl Into<String>) -> ApiError {
    ApiError::Internal {
        message: msg.into(),
        details: None,
    }
}

#[tauri::command]
pub fn get_database_init_status(db_init_status: State<'_, DbInitState>) -> DatabaseInitStatus {
    db_init_status.rx.borrow().clone()
}
