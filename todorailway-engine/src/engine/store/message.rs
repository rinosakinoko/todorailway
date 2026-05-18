use chrono::{DateTime, Utc};
use todorailway_core::models::RawSchedule;
use todorailway_types::ScheduleKey;
use tokio::sync::oneshot;
use uuid::Uuid;

pub struct StoreRequest {
    pub(crate) res_tx: oneshot::Sender<StoreResponse>,
    pub(crate) request_category: RequestType,
}

pub enum ResponceFunction {
    Oneshot(Box<dyn Fn(StoreResponse) + Send>),
}

pub enum RequestType {
    InstanceScheduleFromKey { schedule_id: ScheduleKey },
    InstanceScheduleFromNow { now: DateTime<Utc> },
}

pub struct StoreResponse {
    pub(crate) response_type: ResponseType,
}

pub enum ResponseType {
    LoadInstanceScheduleFromKey { schedule: RawSchedule },
    LoadInstanceScheduleFromNow { schedule: RawSchedule },
}

pub struct StoreJobId(Uuid);
