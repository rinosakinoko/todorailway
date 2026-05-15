use chrono::{DateTime, Utc};
use todorailway_core::{
    CoreError,
    dispatch_session::dto::{CoreDispatcherView, PersistenceRequest},
};
use todorailway_types::TaskId;
use tokio::sync::oneshot;

pub(crate) struct DispatchRequest {
    pub(crate) res_tx: oneshot::Sender<DispatchResponse>,
    pub(crate) request_type: RequestType,
}
pub(crate) enum RequestType {
    Start { now: DateTime<Utc> },
    Next { now: DateTime<Utc> },
    CompleteTask { task_id: TaskId, now: DateTime<Utc> },
}

pub(crate) type DispatchResponse = Result<(CoreDispatcherView, PersistenceRequest), CoreError>;
