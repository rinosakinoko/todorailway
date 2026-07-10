use chrono::{DateTime, Utc};
use nonempty_collections::NonEmptyIterator;

use crate::{
    dispatch_session::{
        dto::{actual::CoreActualDataDelta, dispatcher_snapshot::CoreDispatcherSnapshot},
        error::{InvalidOperationError, InvariantViolatedError},
        inspector::{
            find_next_timeline_element_based_on_id, find_next_train_path_based_on_id,
            find_train_path_from_id,
        },
        train_dispatcher::status::DispatcherInternalStatus,
        CoreDispatchError,
    },
    models::{Schedule, TimelineElement, TrainPath, ValidatedTimeRange},
};
use todorailway_types::{ScheduleKey, TimelineElementId, TrainPathId};

#[derive(Debug, Clone)]
pub(crate) struct TrainDispatcher {
    schedule_key: ScheduleKey,
    status: DispatcherInternalStatus,
}

impl TrainDispatcher {
    pub(crate) fn new(schedule: &Schedule) -> Self {
        let first_path_id = *schedule.train_paths().next().0.id();
        Self {
            schedule_key: *schedule.key(),
            status: DispatcherInternalStatus::new(first_path_id),
        }
    }

    pub(crate) fn restore(snapshot: CoreDispatcherSnapshot) -> Self {
        Self {
            schedule_key: *snapshot.schedule_key(),
            status: DispatcherInternalStatus::restore(snapshot),
        }
    }

    pub(crate) fn snapshot(&self) -> CoreDispatcherSnapshot {
        CoreDispatcherSnapshot::from(self.schedule_key, self.status.clone())
    }

    pub(crate) fn progress(
        &mut self,
        now: DateTime<Utc>,
        schedule: &Schedule,
    ) -> Result<(CoreDispatcherSnapshot, Vec<CoreActualDataDelta>), CoreDispatchError> {
        let (new_status, deltas) = match &self.status {
            DispatcherInternalStatus::BeforeDeparture { next_path_id, .. } => {
                Self::progress_from_before_departure(*next_path_id, now, schedule)?
            }

            DispatcherInternalStatus::SegmentRunning {
                path_id,
                elem_id,
                started_at,
                ..
            } => Self::progress_from_segment_running(*path_id, *elem_id, *started_at, now)?,

            DispatcherInternalStatus::BufferRunning {
                path_id,
                elem_id,
                started_at,
                ..
            } => {
                Self::progress_from_buffer_running(*path_id, *elem_id, *started_at, now, schedule)?
            }

            DispatcherInternalStatus::Finished => {
                return Err(InvalidOperationError::AlreadyFinished.into());
            }
        };

        self.status = new_status;
        let snapshot = self.snapshot();
        Ok((snapshot, deltas))
    }
    fn progress_from_before_departure(
        next_path_id: TrainPathId,
        now: DateTime<Utc>,
        schedule: &Schedule,
    ) -> Result<(DispatcherInternalStatus, Vec<CoreActualDataDelta>), CoreDispatchError> {
        let next_path = find_train_path_from_id(schedule, next_path_id).ok_or(
            InvariantViolatedError::TrainPathRefBroken {
                path_id: next_path_id,
            },
        )?;
        let first_elem = next_path.timeline_elements().next().0;

        let new_status = DispatcherInternalStatus::SegmentRunning {
            path_id: *next_path.id(),
            elem_id: *first_elem.id(),
            started_at: now,
        };
        Ok((new_status, Vec::new()))
    }

    fn progress_from_segment_running(
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        started_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<(DispatcherInternalStatus, Vec<CoreActualDataDelta>), CoreDispatchError> {
        let delta = vec![CoreActualDataDelta::TimelineElement {
            element_id: elem_id,
            time_range: ValidatedTimeRange::new(started_at, now).map_err(|e| {
                InvariantViolatedError::InvalidCoreActualData {
                    details: "the timelyne element ends before stars".to_string(),
                    source: Some(Box::new(e)),
                }
            })?,
        }];

        let new_status = DispatcherInternalStatus::BufferRunning {
            path_id,
            elem_id,
            segment_started_at: started_at,
            started_at: now,
        };
        Ok((new_status, delta))
    }

    fn progress_from_buffer_running(
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        started_at: DateTime<Utc>,
        now: DateTime<Utc>,
        schedule: &Schedule,
    ) -> Result<(DispatcherInternalStatus, Vec<CoreActualDataDelta>), CoreDispatchError> {
        let cur_path = find_train_path_from_id(schedule, path_id)
            .ok_or(InvariantViolatedError::TrainPathRefBroken { path_id })?;
        let next_elem = Self::find_next_elem(cur_path, elem_id)?;

        let deltas = vec![CoreActualDataDelta::TimelineElement {
            element_id: elem_id,
            time_range: ValidatedTimeRange::new(started_at, now).map_err(|e| {
                InvariantViolatedError::InvalidCoreActualData {
                    details: "the timelyne element ends before stars".to_string(),
                    source: Some(Box::new(e)),
                }
            })?,
        }];

        let new_status = match next_elem {
            Some(next_elem) => DispatcherInternalStatus::SegmentRunning {
                path_id,
                elem_id: *next_elem.id(),
                started_at: now,
            },

            None => {
                let next_path = Self::find_next_path(schedule, Some(path_id))?;

                match next_path {
                    Some(next_path) => DispatcherInternalStatus::BeforeDeparture {
                        prev_path_id: Some(path_id),
                        next_path_id: *next_path.id(),
                    },
                    None => DispatcherInternalStatus::Finished {},
                }
            }
        };

        Ok((new_status, deltas))
    }

    fn find_next_path(
        schedule: &Schedule,
        prev_path_id: Option<TrainPathId>,
    ) -> Result<Option<&TrainPath>, InvariantViolatedError> {
        match prev_path_id {
            Some(id) => find_next_train_path_based_on_id(schedule, id)
                .map_err(|_| InvariantViolatedError::TrainPathRefBroken { path_id: id }),
            None => Ok(Some(schedule.train_paths().next().0)),
        }
    }

    fn find_next_elem(
        path: &TrainPath,
        prev_elem_id: TimelineElementId,
    ) -> Result<Option<&TimelineElement>, InvariantViolatedError> {
        find_next_timeline_element_based_on_id(path, prev_elem_id).map_err(|_| {
            InvariantViolatedError::TimelineElementRefBroken {
                element_id: prev_elem_id,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, Utc};
    use nonempty_collections::NonEmptyIterator;

    use crate::{
        dispatch_session::train_dispatcher::{
            command::TrainDispatchCommand, dispatcher::TrainDispatcher,
            status::DispatcherInternalStatus,
        },
        models::{validated::Schedule, Schedule},
        test_fixture::raw::{schedule_1path_2elem_set, schedule_2path_each_1elem_set},
    };

    fn base_time() -> DateTime<Utc> {
        Utc::now()
    }
    fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
        base_time() + Duration::minutes(minutes)
    }

    #[test]
    fn start_from_before_first_path() {
        let raw = schedule_1path_2elem_set(base_time());
        let schedule: Schedule = raw.try_into().unwrap();
        let first_path_id = *schedule.train_paths().next().0.id();
        let mut dispatcher = TrainDispatcher::new(&schedule);

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDeparture {
                prev_path_id: None,
                next_path_id: first_path_id,
            }
        ));

        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::SegmentRunning { .. }
        ));
    }

    #[test]
    fn next_moves_to_next_elem_and_emits_material() {
        // given
        let raw = schedule_1path_2elem_set(base_time());
        let schedule: Schedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(&schedule);

        dispatcher
            .progress(base_time_plus_minutes(25), &schedule)
            .unwrap();

        // when
        let result = dispatcher.progress(base_time_plus_minutes(25), &schedule);

        // then
        assert!(result.is_ok());
        assert!(!result.unwrap().1.is_empty());
    }

    #[test]
    fn next_on_last_elem_on_last_path_moves_to_finished_and_emits_material() {
        let raw = schedule_1path_2elem_set(base_time());
        let schedule: Schedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();

        let _ = dispatcher.progress(base_time_plus_minutes(45), &schedule);
        let _ = dispatcher.progress(base_time_plus_minutes(50), &schedule);
        let _ = dispatcher.progress(base_time_plus_minutes(55), &schedule);
        let result = dispatcher.progress(base_time_plus_minutes(60), &schedule);

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::Finished,
        ));
        assert!(result.is_ok());
        assert!(!result.unwrap().1.is_empty());
    }

    #[test]
    fn next_on_last_elem_moves_to_before_and_emits_material() {
        let raw = schedule_2path_each_1elem_set(base_time());
        let schedule: Schedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();

        let _ = dispatcher.progress(base_time_plus_minutes(45), &schedule);
        let result = dispatcher.progress(base_time_plus_minutes(50), &schedule);

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDeparture { .. },
        ));

        assert!(result.is_ok());
        assert!(!result.unwrap().1.is_empty());
    }

    #[test]
    fn next_with_time_backward_returns_error() {
        let raw = schedule_2path_each_1elem_set(base_time());
        let schedule: Schedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();

        let result = dispatcher.progress(base_time_plus_minutes(15), &schedule);

        assert!(result.is_err());
    }
}
