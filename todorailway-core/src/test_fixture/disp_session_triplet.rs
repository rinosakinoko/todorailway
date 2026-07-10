use crate::{
    dispatch_session::{CoreDispatchError, CoreDispatchSession, CoreRestoreTriplet},
    models::ScheduleMapping,
};

fn setup_session(schedule: ScheduleMapping) -> CoreDispatchSession {
    match CoreDispatchSession::new(schedule) {
        Ok(s) => s,
        Err(e) => {
            panic!("failed to setup session: {:?}", e);
        }
    }
}

pub fn triplet_after<F, T>(schedule: ScheduleMapping, operations: F) -> CoreRestoreTriplet
where
    F: FnOnce(&mut CoreDispatchSession) -> Result<T, CoreDispatchError>,
{
    let mut session = setup_session(schedule.clone());
    operations(&mut session).unwrap();
    session.into_restore_triplet()
}
