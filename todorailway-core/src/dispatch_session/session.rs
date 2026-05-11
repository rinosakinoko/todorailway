use crate::{
    actual::ActualData, dispatcher::TrainDispatcher, id::DispatchSessionId,
    validated::ValidatedSchedule,
};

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
