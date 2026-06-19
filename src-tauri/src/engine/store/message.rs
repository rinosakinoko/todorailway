use todorailway_io::{DispatchSessionInitData, IoError, IoSchedule, PersistenceRequest};
use tokio::sync::oneshot;

pub enum StoreRequest {
    ApplyPersistenceRequest {
        persistence_request: PersistenceRequest,
        res_tx: oneshot::Sender<Result<(), IoError>>,
    },
    LoadNextAvailableDispatchSessionInit {
        res_tx: oneshot::Sender<Result<DispatchSessionInitData, IoError>>,
    },
    SaveInstanceSchedule {
        schedule: IoSchedule,
        res_tx: oneshot::Sender<Result<(), IoError>>,
    },
    ArchiveInstanceSchedule {
        schedule_id: String,
        schedule_version: i64,
        res_tx: oneshot::Sender<Result<(), IoError>>,
    },
}
