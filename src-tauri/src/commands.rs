use crate::engine::EngineHandler;
use tauri::{AppHandle, Manager};
use todorailway_contracts::{ApiError, DispatchCommandForm, OperationCommandForm, OperationInfo};
use tracing::{instrument, Span};

use uuid::Uuid;

// trace_id: 1つのフロー全体（UI→コマンド→store→core）
// command_id: 1回のコマンド呼び出し単位

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_dispatch_command", skip_all, fields(%trace_id,%command_id, command = %command.kind(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_dispatch_command(
    app_handle: AppHandle,
    command: DispatchCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_dispatch_command(command.into(), Span::current())
        .await
        .inspect_err(|e| {
            tracing::error!(
                event = "request.failed",
                error_message = %e,
                error_chain = ?error_chain_strings(&e),
            )
        })
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_operation_command", skip_all, fields(%trace_id,%command_id, command = %command.kind(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_operation_command(
    app_handle: AppHandle,
    command: OperationCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_operation_command(command.into(), Span::current())
        .await
        .inspect_err(|e| {
            tracing::error!(
                event = "request.failed",
                error_message = %e,
                error_chain = ?error_chain_strings(&e),
            )
        })
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.get_operation_info", skip_all, fields(%trace_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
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
                error_message = %e,
                error_chain = ?error_chain_strings(&e),
            )
        })
        .map_err(Into::into)
}

fn get_engine_handler(app_handle: &AppHandle) -> &EngineHandler {
    app_handle.state::<EngineHandler>().inner()
}

pub fn error_chain_strings(e: &dyn std::error::Error) -> Vec<String> {
    let mut chain_strings = vec![e.to_string()];
    let mut cur_err: Option<&dyn std::error::Error> = Some(e);

    while let Some(err) = cur_err {
        cur_err = err.source();
        if let Some(src) = cur_err {
            chain_strings.push(src.to_string());
        }
    }
    chain_strings
}
