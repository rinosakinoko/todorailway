use std::sync::Mutex;

use chrono::{DateTime, Utc};
use tauri::{Manager, Runtime};
use todorailway_app::{self, TodorailwayApp};

use crate::errors::ApiError;

#[tauri::command]
pub async fn init_schedule_for_now<R: Runtime>(
    app: tauri::AppHandle<R>,
    now: DateTime<Utc>,
) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.init_from_now(now))
}

#[tauri::command]
pub async fn activate_first_path<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.activate_first_path())
}

#[tauri::command]
pub async fn start_first_element<R: Runtime>(
    app: tauri::AppHandle<R>,
    now: DateTime<Utc>,
) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.start_first_element(now))
}

#[tauri::command]
pub async fn finish_current_element<R: Runtime>(
    app: tauri::AppHandle<R>,
    now: DateTime<Utc>,
) -> Result<(), ApiError> {
    let _ = command_todorailway_app(app, |tdr| tdr.finish_current_element(now))?;
    Ok(())
}

#[tauri::command]
pub async fn proceed_to_next_element<R: Runtime>(
    app: tauri::AppHandle<R>,
    now: DateTime<Utc>,
) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.proceed_to_next_element(now))
}

#[tauri::command]
pub async fn finish_current_path<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), ApiError> {
    let _ = command_todorailway_app(app, |tdr| tdr.finish_current_path())?;
    Ok(())
}

#[tauri::command]
pub async fn proceed_to_next_path<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), ApiError> {
    command_todorailway_app(app, |tdr| tdr.proceed_to_next_path())
}

// #[tauri::command]
// pub async fn get_active_path<R: Runtime>(
//     app: tauri::AppHandle<R>,
// ) -> Result<RawTrainPath, ApiError> {
//     command_todorailway_app(app, |tdr| tdr.get_active_path())
// }
// #[tauri::command]
// pub async fn get_active_element<R: Runtime>(
//     app: tauri::AppHandle<R>,
// ) -> Result<RawTimelineElement, ApiError> {
//     command_todorailway_app(app, |tdr| tdr.get_active_element())
// }

fn command_todorailway_app<F, T, E, R>(app: tauri::AppHandle<R>, command: F) -> Result<T, ApiError>
where
    F: FnOnce(&mut TodorailwayApp) -> Result<T, E>,
    E: Into<ApiError>,
    R: Runtime,
{
    // setupで登録したTodorailwayAppの共有状態をロックして取り出す
    let tdr = app.state::<Mutex<TodorailwayApp>>();
    let mut locked = tdr
        .lock()
        .map_err(|_| ApiError::TodorailwayAppLockPoisoned)?;
    command(&mut locked).map_err(Into::into)
}
