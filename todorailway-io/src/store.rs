use async_trait::async_trait;

use crate::{IoError, IoSchedule, PersistenceRequest, RestoreTriplet};

#[async_trait]
pub trait TodorailwayStore: Send + Sync + 'static {
    async fn apply_persistence_request(&self, request: PersistenceRequest) -> Result<(), IoError>;

    async fn load_next_available_dispatch_session_init(
        &self,
    ) -> Result<DispatchSessionInitData, IoError>;

    async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError>;

    async fn archive_instance_schedule(
        &self,
        schedule_id: &str,
        schedule_version: i64,
    ) -> Result<(), IoError>;
}

pub enum DispatchSessionInitData {
    NoSchedule,
    ScheduleWithoutRestoration(IoSchedule),
    Restorable(RestoreTriplet),
}
