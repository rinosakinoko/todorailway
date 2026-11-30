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
    let (store_handler, store_join_handle) = match setup_store(cfg) {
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
    let engine_join_handle = async_runtime::spawn(async move { actor.run_loop().await });

    // joinhandle監視タスクを追加
    // tokioじゃなくてtauriのやつやで気をつけて
    // https://docs.rs/tauri/latest/tauri/async_runtime/enum.JoinHandle.html
    async_runtime::spawn(async move {
        if let Err(join_err) = engine_join_handle.await {
            tracing::error!(
                event = "engine.actor.terminated",
                error = ?join_err,
                "EngineActor terminated unexpectedly; exiting application"
            );

            #[cfg(test)]
            eprintln!(
                "EngineActor terminated unexpectedly; exiting application: {:?}",
                join_err
            );
        }
    });
    async_runtime::spawn(async move {
        if let Err(join_err) = store_join_handle.await {
            tracing::error!(
                event = "store.task.terminated",

                error = ?join_err,
                "Store task terminated unexpectedly; exiting application"
            );

            #[cfg(test)]
            eprintln!(
                "Store task terminated unexpectedly; exiting application: {:?}",
                join_err
            );
        }
    });

    tracing::debug!(event = "engine.setup.completed", status = "success",);
    Ok(EngineHandler::new(tx))
}
