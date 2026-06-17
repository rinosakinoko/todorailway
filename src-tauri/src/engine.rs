use tauri::async_runtime;
use todorailway_engine::TodorailwayEngine;

mod actor;
mod handler;
mod message;
mod store;

use tokio::sync::mpsc;

pub(crate) use crate::engine::{handler::EngineHandler, store::setup_store, store::StoreCfg};
use crate::{engine::actor::EngineActor, error::BackendError};

#[tracing::instrument(level = tracing::Level::INFO, name = "engine.setup", fields(cfg))]
pub(crate) fn setup_engine(cfg: StoreCfg) -> Result<EngineHandler, BackendError> {
    let (store_handler, store_join_handle) = match setup_store(cfg, true) {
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
    let engine_join_handle = async_runtime::spawn(async move {
        actor.run_loop().await;
    });

    tracing::debug!(event = "engine.setup.completed", status = "success",);
    Ok(EngineHandler::new(tx))
}
