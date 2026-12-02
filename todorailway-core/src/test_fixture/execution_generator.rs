use crate::{
    dispatch_session::{CoreDispatchError, DispatchSession, ScheduleExecution},
    models::ScheduleMapping,
};

fn setup_session(schedule: ScheduleMapping) -> DispatchSession {
    match DispatchSession::new(schedule) {
        Ok(s) => s,
        Err(e) => {
            panic!("failed to setup session: {:?}", e);
        }
    }
}

pub fn create_execution<F, T>(schedule: ScheduleMapping, operations: F) -> ScheduleExecution
where
    F: FnOnce(&mut DispatchSession) -> Result<T, CoreDispatchError>,
{
    let mut session = setup_session(schedule.clone());
    operations(&mut session).unwrap();
    session.execution().clone()
}
