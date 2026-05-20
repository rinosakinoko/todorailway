use todorailway_engine::TodorailwayEngine;

mod actor;
mod handler;
mod message;
mod store;

pub(crate) use store::AppDirInfo;
use tokio::sync::mpsc;

use crate::engine::actor::EngineActor;
pub(crate) use crate::engine::{handler::EngineHandler, store::setup_store};

pub(crate) fn setup_engine(dir_info: AppDirInfo) -> EngineHandler {
    let store = Box::new(setup_store(dir_info));
    let engine = TodorailwayEngine::new(store);
    let (tx, rx) = mpsc::channel(32);
    let mut actor = EngineActor::new(engine, rx);
    tokio::spawn(async move {
        actor.run_loop().await;
    });
    EngineHandler::new(tx)
}
