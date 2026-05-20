use todorailway_engine::TodorailwayEngine;

mod store;

pub(crate) use store::AppDirInfo;
use tokio::sync::mpsc;

use crate::engine::store::setup_store;

pub(crate) fn setup_engine(dir_info: AppDirInfo) -> EngineHandler {
    let store = Box::new(setup_store(dir_info));
    let engine = TodorailwayEngine::new(store);
    let (tx, rx) = mpsc::channel(32);
    let mut actor = EngineActor { engine, rx };
    tokio::spawn(async move {
        actor.run_loop().await;
    });
    EngineHandler { tx }
}

pub(crate) struct EngineHandler {
    tx: mpsc::Sender<()>,
}
struct EngineActor {
    engine: TodorailwayEngine,
    rx: mpsc::Receiver<()>,
}

impl EngineActor {
    pub(crate) async fn run_loop(&mut self) {
        tracing::info!("EngineActor: run_loopを開始します。");
        while let Some(_) = self.rx.recv().await {
            // contractsあたりの仕様を固めたうえで実装すること。
        }
        tracing::info!("EngineActor: rx.recv()がNoneを返したので、ループを終了します。");
    }
}
