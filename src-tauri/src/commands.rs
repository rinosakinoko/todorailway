use crate::engine::EngineHandler;
use tauri::{AppHandle, Manager};
use todorailway_contracts::{ApiError, DispatchCommandForm, OperationCommandForm, OperationInfo};
use tracing::{instrument, Span};

use uuid::Uuid;

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_dispatch_command", skip_all, fields(%trace_id, command = %command.kind(),), ret(level=tracing::Level::DEBUG))]
pub async fn apply_dispatch_command(
    app_handle: AppHandle,
    command: DispatchCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_dispatch_command(command.into(), command_id, Span::current())
        .await
        .inspect_err(|e| {
            tracing::error!(
                event = "request.failed",
                error = ?serde_json::to_value(e).unwrap_or(serde_json::Value::Null)
            )
        })
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_operation_command", skip_all, fields(%trace_id, command = %command.kind(),), ret(level=tracing::Level::DEBUG))]
pub async fn apply_operation_command(
    app_handle: AppHandle,
    command: OperationCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_operation_command(command.into(), command_id, Span::current())
        .await
        .inspect_err(|e| tracing::error!(event = "request.failed",   error = ?serde_json::to_value(e).unwrap_or(serde_json::Value::Null)))
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.get_operation_info", skip_all, fields(%trace_id), ret(level=tracing::Level::DEBUG))]
pub async fn get_operation_info(
    app_handle: AppHandle,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .get_operation_info(Span::current())
        .await
        .inspect_err(|e| {
            tracing::error!(
                event = "request.failed",
                error = ?serde_json::to_value(e).unwrap_or(serde_json::Value::Null)
            )
        })
        .map_err(Into::into)
}

fn get_engine_handler(app_handle: &AppHandle) -> &EngineHandler {
    app_handle.state::<EngineHandler>().inner()
}
