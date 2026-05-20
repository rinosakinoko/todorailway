use chrono::{DateTime, Utc};
use todorailway_io::{DispatchSessionInitData, IoError, PersistenceRequest};
use tokio::sync::oneshot;

pub enum StoreRequest {
    ApplyPersistenceRequest {
        persistence_request: PersistenceRequest,
        res_tx: oneshot::Sender<Result<(), IoError>>,
    },
    LoadDispatchSessionInitLatest {
        now: DateTime<Utc>,
        res_tx: oneshot::Sender<Result<DispatchSessionInitData, IoError>>,
    },
}
