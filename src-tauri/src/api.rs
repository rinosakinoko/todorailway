use tauri::{async_runtime, Manager};
use todorailway_app::TodorailwayApp;
use todorailway_contracts::{ActionForm, ApiError, OperationInfo};

pub fn get_operation_info(app: tauri::AppHandle) -> Result<OperationInfo, ApiError> {
    // setupで登録したTodorailwayAppの共有状態をロックして取り出す
    let tdr = app.state::<std::sync::Mutex<TodorailwayApp>>();
    let mut locked = tdr.lock().map_err(|_| ApiError::Internal {
        message: "TodorailwayAppのロックを取得できませんでした。".to_string(),
        details: None,
    })?;
    locked.get_current_operation_info()
}

pub async fn action_from_command(
    app: tauri::AppHandle,
    form: ActionForm,
) -> Result<OperationInfo, ApiError> {
    let cmd = form.into_command();

    // setupで登録したTodorailwayAppの共有状態をロックして取り出す
    let tdr = app.state::<async_runtime::Mutex<TodorailwayApp>>();

    let mut locked = tdr.lock().await;
    locked.action(cmd).await
}
