use crate::engine::EngineHandler;
use tauri::{AppHandle, Manager};
use todorailway_contracts::{ApiError, DispatchCommand, OperationInfo};

#[tauri::command]
pub async fn apply_dispatch_command(
    app_handle: AppHandle,
    command: DispatchCommand,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler.apply_dispatch_command(command).await
}

fn get_engine_handler(app_handle: &AppHandle) -> &EngineHandler {
    app_handle.state::<EngineHandler>().inner()
}
