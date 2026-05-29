use crate::engine::EngineHandler;
use tauri::{AppHandle, Manager};
use todorailway_contracts::{ApiError, DispatchCommandForm, OperationCommandForm, OperationInfo};
use tracing::instrument;
use uuid::Uuid;

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_dispatch_command.requested", skip(app_handle), fields(%trace_id, ?command))]
pub async fn apply_dispatch_command(
    app_handle: AppHandle,
    command: DispatchCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    let result = engine_handler
        .apply_dispatch_command(command.into(), command_id)
        .await;

    match &result {
        Ok(_) => tracing::info!(
            event = "cmd.apply_dispatch_command.completed",
            status = "success",
        ),
        Err(e) => {
            tracing::error!(event = "cmd.apply_dispatch_command.completed", status = "error", error = ?e)
        }
    }
    result
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_operation_command.requested", skip(app_handle), fields(%trace_id, ?command))]
pub async fn apply_operation_command(
    app_handle: AppHandle,
    command: OperationCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    let result = engine_handler
        .apply_operation_command(command.into(), command_id)
        .await;
    match &result {
        Ok(_) => tracing::info!(
            event = "cmd.apply_operation_command.completed",
            status = "success",
        ),
        Err(e) => {
            tracing::error!(event = "cmd.apply_operation_command.completed", status = "error", error = ?e)
        }
    }
    result
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.get_operation_info.requested", skip(app_handle), fields(%trace_id))]
pub async fn get_operation_info(
    app_handle: AppHandle,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    let result = engine_handler.get_operation_info().await;

    match &result {
        Ok(_) => tracing::info!(
            event = "cmd.get_operation_info.completed",
            status = "success",
        ),
        Err(e) => {
            tracing::error!(event = "cmd.get_operation_info.completed", status = "error", error = ?e)
        }
    }
    result
}

fn get_engine_handler(app_handle: &AppHandle) -> &EngineHandler {
    app_handle.state::<EngineHandler>().inner()
}
