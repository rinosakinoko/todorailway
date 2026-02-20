use todorailway_core::{error::CoreError, logic::dispatcher};

#[tauri::command]
pub async fn setup_train_dispatcher() -> Result<(), CoreError> {
    unimplemented!()
}
