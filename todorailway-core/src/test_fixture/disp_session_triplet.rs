#![cfg(test)]

use crate::{
    dispatch_session::{CoreDispatchSession, RestoreTriplet},
    models::RawSchedule,
    CoreError,
};

fn setup_session(schedule: RawSchedule) -> CoreDispatchSession {
    CoreDispatchSession::new(schedule).unwrap()
}

pub fn triplet_after<F, T>(schedule: RawSchedule, operations: F) -> RestoreTriplet
where
    F: FnOnce(&mut CoreDispatchSession) -> Result<T, CoreError>,
{
    let mut session = setup_session(schedule.clone());
    operations(&mut session).unwrap();
    session.into_restore_triplet()
}
