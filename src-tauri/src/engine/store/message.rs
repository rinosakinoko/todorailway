use chrono::{DateTime, Utc};
use todorailway_io::{DispatchSessionInitData, IoError, IoSchedule, PersistenceRequest};
use todorailway_types::ScheduleKey;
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
    SaveInstanceSchedule {
        schedule: IoSchedule,
        res_tx: oneshot::Sender<Result<(), IoError>>,
    },
    ArchiveInstanceSchedule {
        schedule_key: ScheduleKey,
        res_tx: oneshot::Sender<Result<(), IoError>>,
    },
}
