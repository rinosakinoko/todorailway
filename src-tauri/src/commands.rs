use crate::engine::EngineHandler;
use tauri::{AppHandle, Manager};
use todorailway_contracts::{ApiError, DispatchCommandForm, OperationCommandForm, OperationInfo};

#[tauri::command]
pub async fn apply_dispatch_command(
    app_handle: AppHandle,
    command: DispatchCommandForm,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler.apply_dispatch_command(command.into()).await
}

#[tauri::command]
pub async fn apply_operation_command(
    app_handle: AppHandle,
    command: OperationCommandForm,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler.apply_operation_command(command.into()).await
}

#[tauri::command]
pub async fn get_operation_info(app_handle: AppHandle) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler.get_operation_info().await
}

fn get_engine_handler(app_handle: &AppHandle) -> &EngineHandler {
    app_handle.state::<EngineHandler>().inner()
}
