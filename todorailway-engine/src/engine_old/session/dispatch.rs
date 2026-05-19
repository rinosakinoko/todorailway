use crate::EngineError;
use chrono::{DateTime, Utc};
use todorailway_core::{dispatch_session::RestoreTriplet, models::RawSchedule};
use todorailway_types::TaskId;
pub(crate) mod actor;
pub(crate) mod handler;
pub(crate) mod message;

#[async_trait::async_trait]
pub trait DispatchSession {
    fn new_dispatch(schedule: RawSchedule) -> Result<Self, EngineError>
    where
        Self: Sized;

    fn restore_dispatch(triplet: RestoreTriplet) -> Result<Self, EngineError>
    where
        Self: Sized;

    async fn start(&mut self, now: DateTime<Utc>) -> Result<(), EngineError>;

    async fn next(&mut self, now: DateTime<Utc>) -> Result<(), EngineError>;

    async fn complete_task(
        &mut self,
        task_id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<(), EngineError>;

    async fn temporarily_close(&mut self, now: DateTime<Utc>) -> Result<(), EngineError>;

    async fn terminate(&mut self, now: DateTime<Utc>) -> Result<(), EngineError>;
}
