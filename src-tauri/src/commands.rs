use chrono::{DateTime, Utc};
use todorailway_app;

#[tauri::command]
async fn init_schedule_for_now(now: DateTime<Utc>) -> Result<(), String> {
    Ok(())
}
