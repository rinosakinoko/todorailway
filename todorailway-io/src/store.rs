use async_trait::async_trait;
use todorailway_core::{
    dispatch_session::{RestoreTriplet, dto::PersistenceRequest},
    models::RawSchedule,
};

use crate::IoError;

#[async_trait]
pub trait TodorailwayStore: Send + Sync {
    async fn apply_persistence_request(&self, request: PersistenceRequest) -> Result<(), IoError>;

    async fn load_dispatch_session_init_latest(&self) -> Result<DispatchSessionInitData, IoError>;
}

pub enum DispatchSessionInitData {
    NoSchedule,
    ScheduleWithoutRestoration(RawSchedule),
    Restorable(RestoreTriplet),
}
