use crate::{
    dispatch_session::{CoreDispatchError, DispatchSession, RestoreTriplet},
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

pub fn triplet_after<F, T>(schedule: ScheduleMapping, operations: F) -> RestoreTriplet
where
    F: FnOnce(&mut DispatchSession) -> Result<T, CoreDispatchError>,
{
    let mut session = setup_session(schedule.clone());
    operations(&mut session).unwrap();
    session.into_restore_triplet()
}
