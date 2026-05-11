use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    dispatch_session::{info::actual::ActualData, train_dispatcher::dispatcher::TrainDispatcher},
    validated::ValidatedSchedule,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DispatchSessionId(Uuid);
impl DispatchSessionId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug)]
pub struct CoreDispatchSession {
    session_id: DispatchSessionId,
    dispatcher: TrainDispatcher,
    schedule: ValidatedSchedule,
    actual: ActualData,
}

impl CoreDispatchSession {
    pub fn new(schedule: ValidatedSchedule) -> Self {
        let session_id = DispatchSessionId::new(uuid::Uuid::new_v4());
        let dispatcher = TrainDispatcher::from(*schedule.key());
        let actual = ActualData::new(*schedule.key());
        Self {
            session_id,
            dispatcher,
            schedule,
            actual,
        }
    }
    pub fn restore(
        schedule: ValidatedSchedule,
        dispatcher: TrainDispatcher,
        actual: ActualData,
    ) -> Self {
        Self {
            session_id: DispatchSessionId::new(uuid::Uuid::new_v4()),
            dispatcher,
            schedule,
            actual,
        }
    }
}
