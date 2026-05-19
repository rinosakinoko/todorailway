use std::path::PathBuf;

use tauri::async_runtime;
use tokio::sync::mpsc;

use crate::engine::store::{actor::StoreActor, handler::StoreHandler};

mod actor;
mod handler;
mod message;

pub(crate) struct AppDirInfo {
    pub app_dir_path: PathBuf,
    pub db_file_name: String,
}

pub(crate) fn setup_store(dir_info: AppDirInfo) -> StoreHandler {
    let (tx, rx) = mpsc::channel(32);
    let handler = StoreHandler::new(tx);
    let mut actor = StoreActor::new(dir_info);
    async_runtime::spawn(async move {
        actor.run_loop(rx).await;
    });
    handler
}
