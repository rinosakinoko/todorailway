use std::sync::Arc;

use chrono::{DateTime, Utc};
use todorailway_core::{
    dispatch_session::{CoreDispatchSessionResponse, RestoreTriplet},
    models::RawSchedule,
};
use todorailway_types::TaskId;

use crate::EngineError;

pub(crate) enum Session {
    Dispatch(Arc<dyn DispatchSession + Send + Sync>),
    Edit(Arc<dyn EditSession + Send + Sync>),
}

impl Session {
    pub fn dispatch(&self) -> Result<Arc<dyn DispatchSession + Send + Sync>, EngineError> {
        match self {
            Session::Dispatch(session) => Ok(session.clone()),
            _ => Err(EngineError::InvalidSession {
                details: "現在のセッションは`Edit`です。".to_string(),
            }),
        }
    }

    pub fn edit(&self) -> Result<Arc<dyn EditSession + Send + Sync>, EngineError> {
        match self {
            Session::Edit(session) => Ok(session.clone()),
            _ => Err(EngineError::InvalidSession {
                details: "現在のセッションは`Dispatch`です。".to_string(),
            }),
        }
    }
}

pub trait SessionGenerator {
    fn new_dispatch(
        &self,
        schedule: RawSchedule,
    ) -> Result<Arc<dyn DispatchSession + Send + Sync>, EngineError>;

    fn restore_dispatch(
        &self,
        triplet: RestoreTriplet,
    ) -> Result<Arc<dyn DispatchSession + Send + Sync>, EngineError>;

    fn new_edit(&self) -> Result<Arc<dyn EditSession + Send + Sync>, EngineError>;
}

#[async_trait::async_trait]
pub trait DispatchSession {
    async fn start(&self, now: DateTime<Utc>) -> Result<CoreDispatchSessionResponse, EngineError>;

    async fn next(&self, now: DateTime<Utc>) -> Result<CoreDispatchSessionResponse, EngineError>;

    async fn complete_task(
        &self,
        task_id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<CoreDispatchSessionResponse, EngineError>;

    async fn temporarily_close(&self, now: DateTime<Utc>) -> Result<(), EngineError>;

    async fn terminate(&self, now: DateTime<Utc>) -> Result<(), EngineError>;
}

#[async_trait::async_trait]
pub trait EditSession {
    // TODO: EditSessionのAPIはMVPでは未定。必要に応じて追加する。
}
