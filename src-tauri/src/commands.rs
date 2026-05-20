use crate::engine::EngineHandler;

fn get_engine_handler(app_handle: tauri::AppHandle) -> EngineHandler {
    app_handle.state::<EngineHandler>().clone()
}
