use tauri::async_runtime;
use todorailway_engine::TodorailwayEngine;

mod actor;
mod handler;
mod message;
mod store;

pub(crate) use store::AppDirInfo;
use tokio::sync::mpsc;

pub(crate) use crate::engine::{handler::EngineHandler, store::setup_store};
use crate::{engine::actor::EngineActor, error::TauriError};

pub(crate) fn setup_engine(dir_info: AppDirInfo) -> Result<EngineHandler, TauriError> {
    let (store_handler, _store_join_handle) = setup_store(dir_info)?;
    let store = Box::new(store_handler);

    let engine = TodorailwayEngine::new(store);
    let (tx, rx) = mpsc::channel(32);

    let mut actor = EngineActor::new(engine, rx);
    let _engine_join_handle = async_runtime::spawn(async move {
        actor.run_loop().await;
    });

    Ok(EngineHandler::new(tx))
}
