use std::sync::Mutex;

use chrono::{DateTime, Utc};
use tauri::Manager;
use todorailway_app::{self, TodorailwayApp};
use todorailway_contracts::{
    ApiError, OperationInfo, RawSchedule, RawTimelineElement, RawTrainPath,
};

#[tauri::command]
pub fn init_schedule_for_now(app: tauri::AppHandle, now: DateTime<Utc>) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.init_from_now(now))
}

#[tauri::command]
pub fn kill_dispatcher(app: tauri::AppHandle) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.kill_dispatcher())
}

#[tauri::command]
pub fn activate_first_path(app: tauri::AppHandle) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.activate_first_path())
}
#[tauri::command]
pub fn start_first_element(app: tauri::AppHandle, now: DateTime<Utc>) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.start_first_element(now))
}

#[tauri::command]
pub fn finish_current_element(app: tauri::AppHandle, now: DateTime<Utc>) -> Result<(), ApiError> {
    let _ = command_todorailway_app(app, |tdr| tdr.finish_current_element(now))?;
    Ok(())
}

#[tauri::command]
pub fn proceed_to_next_element(app: tauri::AppHandle, now: DateTime<Utc>) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.proceed_to_next_element(now))
}

#[tauri::command]
pub fn finish_current_path(app: tauri::AppHandle) -> Result<(), ApiError> {
    let _ = command_todorailway_app(app, |tdr| tdr.finish_current_path())?;
    Ok(())
}

#[tauri::command]
pub fn proceed_to_next_path(app: tauri::AppHandle) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.proceed_to_next_path())
}

#[tauri::command]
pub fn get_operation_info(app: tauri::AppHandle) -> Result<OperationInfo, ApiError> {
    command_todorailway_app(app, |tdr| tdr.get_current_operation_info())
}

fn command_todorailway_app<F, T, E>(app: tauri::AppHandle, command: F) -> Result<T, ApiError>
where
    F: FnOnce(&mut TodorailwayApp) -> Result<T, E>,
    E: Into<ApiError>,
{
    // setupで登録したTodorailwayAppの共有状態をロックして取り出す
    let tdr = app.state::<Mutex<TodorailwayApp>>();
    let mut locked = tdr.lock().map_err(|_| ApiError::Internal {
        message: "TodorailwayAppのロックを取得できませんでした。".to_string(),
        details: None,
    })?;
    command(&mut locked).map_err(Into::into)
}
