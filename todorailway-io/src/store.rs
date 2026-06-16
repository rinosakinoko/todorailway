use async_trait::async_trait;
use chrono::{DateTime, Utc};
use todorailway_types::ScheduleKey;

use crate::{
    IoError,
    models::{IoSchedule, PersistenceRequest, RestoreTriplet},
};

#[async_trait]
pub trait TodorailwayStore: Send + Sync + 'static {
    async fn apply_persistence_request(&self, request: PersistenceRequest) -> Result<(), IoError>;

    async fn load_dispatch_session_init_latest(&self) -> Result<DispatchSessionInitData, IoError>;

    async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError>;

    async fn archive_instance_schedule(&self, schedule_key: ScheduleKey) -> Result<(), IoError>;
}

pub enum DispatchSessionInitData {
    NoSchedule,
    ScheduleWithoutRestoration(IoSchedule),
    Restorable(RestoreTriplet),
}

#[cfg(feature = "test_materials")]
#[async_trait]
pub trait TodorailwayStoreTestExtention: TodorailwayStore {
    async fn _test_load_dispatch_session_init_from_schedule_key(
        &self,
        schedule_key: ScheduleKey,
    ) -> Result<DispatchSessionInitData, IoError>;
}
