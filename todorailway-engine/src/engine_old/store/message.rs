use chrono::{DateTime, Utc};
use todorailway_core::dispatch_session::dto::PersistenceRequest;
use todorailway_io::{DispatchSessionInitData, IoError};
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
