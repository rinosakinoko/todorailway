use todorailway_core::{error::CoreError, logic::dispatcher};

// remember to call `.manage(MyState::default())`
#[tauri::command]
async fn setup_train_dispatcher() -> Result<(), CoreError> {
    unimplemented!()
}
