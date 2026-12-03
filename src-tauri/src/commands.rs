use std::error::Error;

use crate::{engine::EngineHandler, error::BackendError};
use serde_json::json;
use tauri::{AppHandle, Manager};
use todorailway_contracts::{
    ApiError, DispatchCommandForm, DraftScheduleDatabaseCommandForm, DraftScheduleList,
    DraftScheduleView, DraftTemplateScheduleDatabaseCommandForm, DraftTemplateScheduleList,
    DraftTemplateTrainPathDatabaseCommandForm, DraftTemplateTrainPathList,
    DraftTemplateTrainPathView, EditCommandForm, OperationCommandForm, OperationInfo,
    ScheduleDatabaseCommandForm, ScheduleList, ScheduleView, TemplateScheduleDatabaseCommandForm,
    TemplateScheduleList, TemplateTrainPathDatabaseCommandForm, TemplateTrainPathList,
    TemplateTrainPathView,
};
use tracing::{instrument, Span};

use uuid::Uuid;

// 学習メモ：データベース系のコマンドだけ構造体ごとに作成しているけれど、これはシグネチャに返り値を明示して型安全性を担保するためなので大丈夫。
// 「返り値を型のシグネチャ（型定義）で明確に表現する」ための今回の設計は、Rustにおけるベストプラクティスなのでそこまで不安にならなくても大丈夫。コードの重複が気になってきたらマクロにまとめるとかすればよいです。
// 学習メモ：「シグネチャが同じならenumでコマンドにまとめる」「シグネチャが異なるなら別々に作成する」戦場の鉄則ゥ★

// trace_id: 1つのフロー全体（UI→コマンド→store→core）
// command_id: 1回のコマンド呼び出し単位

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_dispatch_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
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
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_edit_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_edit_command(
    app_handle: AppHandle,
    command: EditCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<OperationInfo, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_edit_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_operation_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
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
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_schedule_database_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))
]
pub async fn apply_schedule_database_command(
    app_handle: AppHandle,
    command: ScheduleDatabaseCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<ScheduleList, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_schedule_database_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_template_schedule_database_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_template_schedule_database_command(
    app_handle: AppHandle,
    command: TemplateScheduleDatabaseCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<TemplateScheduleList, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_template_schedule_database_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_template_train_path_database_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_template_train_path_database_command(
    app_handle: AppHandle,
    command: TemplateTrainPathDatabaseCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<TemplateTrainPathList, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_template_train_path_database_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_draft_schedule_database_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_draft_schedule_database_command(
    app_handle: AppHandle,
    command: DraftScheduleDatabaseCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<DraftScheduleList, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_draft_schedule_database_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_draft_template_schedule_database_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_draft_template_schedule_database_command(
    app_handle: AppHandle,
    command: DraftTemplateScheduleDatabaseCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<DraftTemplateScheduleList, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_draft_template_schedule_database_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.apply_draft_template_train_path_database_command", skip_all, fields(%trace_id,%command_id, command = %command.kind_str(),layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn apply_draft_template_train_path_database_command(
    app_handle: AppHandle,
    command: DraftTemplateTrainPathDatabaseCommandForm,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<DraftTemplateTrainPathList, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .apply_draft_template_train_path_database_command(command.into(), Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_schedule", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn load_schedule(
    app_handle: AppHandle,
    schedule_id: Uuid,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<ScheduleView, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_schedule(schedule_id, Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_draft_schedule", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn load_draft_schedule(
    app_handle: AppHandle,
    draft_schedule_id: Uuid,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<DraftScheduleView, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_draft_schedule(draft_schedule_id, Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_template_train_path", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn load_template_train_path(
    app_handle: AppHandle,
    template_train_path_id: Uuid,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<TemplateTrainPathView, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_template_train_path(template_train_path_id, Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_draft_template_train_path", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn load_draft_template_train_path(
    app_handle: AppHandle,
    draft_template_train_path_id: Uuid,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<DraftTemplateTrainPathView, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_draft_template_train_path(draft_template_train_path_id, Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_execution_meta_vec", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn load_execution_meta_vec(
    app_handle: AppHandle,
    search_start_utc: todorailway_contracts::SerializableUtc,
    search_end_utc: todorailway_contracts::SerializableUtc,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<
    Vec<(
        todorailway_contracts::ScheduleExecutionView,
        todorailway_contracts::ScheduleView,
    )>,
    ApiError,
> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_execution_meta_vec(search_start_utc, search_end_utc, Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_execution_by_execution_id", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]

pub async fn load_execution_by_execution_id(
    app_handle: AppHandle,
    execution_id: Uuid,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<
    (
        todorailway_contracts::ScheduleExecutionView,
        Vec<todorailway_contracts::ScheduleExecutionEvent>,
        todorailway_contracts::ScheduleView,
    ),
    ApiError,
> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_execution_by_execution_id(execution_id, Span::current())
        .await
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

#[tauri::command]
#[instrument(level = tracing::Level::INFO, name = "cmd.load_execution_by_schedule_id", skip_all, fields(%trace_id,%command_id, layer = "cmd"), ret(level=tracing::Level::DEBUG))]
pub async fn load_execution_by_schedule_id(
    app_handle: AppHandle,
    schedule_id: Uuid,
    schedule_version: Option<u64>,
    command_id: Uuid,
    trace_id: Uuid,
) -> Result<todorailway_contracts::ScheduleAndExecution, ApiError> {
    let engine_handler = get_engine_handler(&app_handle);
    engine_handler
        .load_execution_by_schedule_id(schedule_id, schedule_version, Span::current())
        .await
        .inspect_err(output_error_log)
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
        .inspect_err(output_error_log)
        .map_err(Into::into)
}

fn get_engine_handler(app_handle: &AppHandle) -> &EngineHandler {
    app_handle.state::<EngineHandler>().inner()
}

fn output_error_log(e: &BackendError) {
    tracing::error!(
        event = "request.failed",
        error_op = e.op(),
        error_kind = e.kind(),
        error_message = %e,
        error_chain_json = %json!(error_chain_strings(e.source())),
    )
}

pub fn error_chain_strings(e: Option<&dyn std::error::Error>) -> Vec<String> {
    let mut chain_strings = vec![e.map(|e| e.to_string()).unwrap_or_default()];
    let mut cur_err = e;

    while let Some(err) = cur_err {
        cur_err = err.source();
        if let Some(src) = cur_err {
            chain_strings.push(src.to_string());
        }
    }
    chain_strings
}
