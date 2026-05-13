#![cfg(test)]

use chrono::Utc;

use crate::{
    dispatch_session::{
        dto::{ActualData, DispatcherSnapshot},
        CoreDispatchSession,
    },
    models::{RawSchedule, ValidatedSchedule},
    CoreError,
};

fn setup_session(schedule: RawSchedule) -> CoreDispatchSession {
    let validated_schedule = ValidatedSchedule::try_from(schedule).unwrap();
    CoreDispatchSession::new(validated_schedule)
}

pub fn triplet_after<F, T>(
    schedule: RawSchedule,
    operations: F,
) -> (RawSchedule, DispatcherSnapshot, ActualData)
where
    F: FnOnce(&mut CoreDispatchSession) -> Result<T, CoreError>,
{
    let mut session = setup_session(schedule.clone());
    operations(&mut session).unwrap();
    session.into_restore_triplet()
}
