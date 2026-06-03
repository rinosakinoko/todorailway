use tauri::async_runtime;
use todorailway_engine::TodorailwayEngine;

mod actor;
mod handler;
mod message;
mod store;

pub(crate) use store::AppDirInfo;
use tokio::sync::mpsc;

pub(crate) use crate::engine::{handler::EngineHandler, store::setup_store};
use crate::{engine::actor::EngineActor, error::BackendError};

#[tracing::instrument(level = tracing::Level::INFO, name = "engine.setup", fields(dir_info))]
pub(crate) fn setup_engine(dir_info: AppDirInfo) -> Result<EngineHandler, BackendError> {
    let (store_handler, _store_join_handle) = match setup_store(dir_info) {
        Ok(result) => result,
        Err(e) => {
            tracing::error!(event = "engine.setup.failed", status = "error", error = ?e,);
            return Err(e);
        }
    };

    let store = Box::new(store_handler);

    let engine = TodorailwayEngine::new(store);
    let (tx, rx) = mpsc::channel(32);

    let mut actor = EngineActor::new(engine, rx);
    let _engine_join_handle = async_runtime::spawn(async move {
        actor.run_loop().await;
    });

    tracing::debug!(event = "engine.setup.completed", status = "success",);
    Ok(EngineHandler::new(tx))
}
