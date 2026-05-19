use todorailway_io::TodorailwayStore;
use tokio::sync::mpsc;

use crate::engine_old::store::message::StoreRequest;

pub(crate) struct StoreActor {
    io: Box<dyn TodorailwayStore>,
}

impl StoreActor {
    pub(crate) fn new(io: Box<dyn TodorailwayStore>) -> Self {
        Self { io }
    }

    pub(crate) async fn run_loop(&mut self, mut rx: mpsc::Receiver<StoreRequest>) {
        tracing::info!("StoreActor: run_loopを開始します。");
        while let Some(request) = rx.recv().await {
            match request {
                StoreRequest::LoadDispatchSessionInitLatest { now, res_tx } => {
                    let result = self.io.load_dispatch_session_init_latest(now).await;
                    let _ = res_tx.send(result);
                }
                StoreRequest::ApplyPersistenceRequest {
                    persistence_request,
                    res_tx,
                } => {
                    let result = self.io.apply_persistence_request(persistence_request).await;
                    let _ = res_tx.send(result);
                }
            };
        }
        tracing::info!("StoreActor: rx.recv()がNoneを返したので、ループを終了します。");
    }
}
