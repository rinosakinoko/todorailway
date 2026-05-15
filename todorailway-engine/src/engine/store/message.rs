use chrono::{DateTime, Utc};
use todorailway_core::models::RawSchedule;
use todorailway_types::ScheduleKey;
use tokio::sync::oneshot;
use uuid::Uuid;

pub struct StoreRequest {
    pub(crate) res_tx: oneshot::Sender<StoreResponse>,
    pub(crate) request_category: RequestCategory,
    // ここにリクエストの内容を定義する
}

pub enum RequestCategory {
    Save(SaveType),
    Load(LoadType),
}
pub enum SaveType {}
pub enum LoadType {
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
