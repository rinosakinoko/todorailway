use chrono::{DateTime, Utc};

use todorailway_io::{
    DispatchSessionInitData, IoError, IoSchedule, PersistenceRequest, TodorailwayStore,
};
use todorailway_types::ScheduleKey;
use tokio::sync::{mpsc, oneshot};

use crate::engine::store::{error::BackendStoreError, message::StoreRequest};

#[derive(Clone)]
pub struct StoreHandler {
    tx: mpsc::Sender<StoreRequest>,
}

#[async_trait::async_trait]
impl TodorailwayStore for StoreHandler {
    async fn load_dispatch_session_init_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<DispatchSessionInitData, IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::LoadDispatchSessionInitLatest { now, res_tx };

        request_store_actor(self.tx.clone(), request, res_rx).await
    }

    async fn apply_persistence_request(
        &self,
        persistence_request: PersistenceRequest,
    ) -> Result<(), IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::ApplyPersistenceRequest {
            persistence_request,
            res_tx,
        };
        request_store_actor(self.tx.clone(), request, res_rx).await
    }

    async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::SaveInstanceSchedule { schedule, res_tx };

        request_store_actor(self.tx.clone(), request, res_rx).await
    }

    async fn archive_instance_schedule(&self, schedule_key: ScheduleKey) -> Result<(), IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::ArchiveInstanceSchedule {
            schedule_key,
            res_tx,
        };

        request_store_actor(self.tx.clone(), request, res_rx).await
    }
}

impl StoreHandler {
    pub(crate) fn new(tx: mpsc::Sender<StoreRequest>) -> Self {
        Self { tx }
    }
}

async fn request_store_actor<T>(
    req_tx: mpsc::Sender<StoreRequest>,
    request: StoreRequest,
    res_rx: oneshot::Receiver<Result<T, IoError>>,
) -> Result<T, IoError> {
    if let Err(e) = req_tx.send(request).await {
        let e = BackendStoreError::StoreUnavailable(Box::new(e));

        return Err(IoError::Internal(Box::new(e)));
    }

    match res_rx.await {
        Ok(result) => result,
        Err(e) => {
            let e = BackendStoreError::StoreUnavailable(Box::new(e));
            Err(IoError::Internal(Box::new(e)))
        }
    }
}
