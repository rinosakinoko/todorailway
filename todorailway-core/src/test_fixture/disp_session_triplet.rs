use crate::{
    dispatch_session::{CoreDispatchSession, CoreRestoreTriplet},
    models::ScheduleMapping,
    CoreError,
};

fn setup_session(schedule: ScheduleMapping) -> CoreDispatchSession {
    CoreDispatchSession::new(schedule).unwrap()
}

pub fn triplet_after<F, T>(schedule: ScheduleMapping, operations: F) -> CoreRestoreTriplet
where
    F: FnOnce(&mut CoreDispatchSession) -> Result<T, CoreError>,
{
    let mut session = setup_session(schedule.clone());
    operations(&mut session).unwrap();
    session.into_restore_triplet()
}
