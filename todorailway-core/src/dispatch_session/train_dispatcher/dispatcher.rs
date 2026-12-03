use chrono::{DateTime, Utc};
use nonempty_collections::NonEmptyIterator;

use crate::{
    dispatch_session::{
        error::{InvalidOperationError, InvariantViolatedError},
        inspector::{
            find_next_timeline_element_based_on_id, find_next_train_path_based_on_id,
            find_train_path_from_id,
        },
        train_dispatcher::status::DispatcherInternalStatus,
        CoreDispatchError, ExecutionEvent, ExecutionEventType, ScheduleExecution,
    },
    models::{Schedule, TimelineElement, TrainPath},
};
use todorailway_types::{TimelineElementId, TrainPathId};

#[derive(Debug, Clone)]
pub(crate) struct TrainDispatcher {
    status: DispatcherInternalStatus,
}

impl TrainDispatcher {
    pub(crate) fn new(schedule: &Schedule) -> Self {
        let first_path_id = *schedule.train_paths().next().0.id();
        Self {
            status: DispatcherInternalStatus::new(first_path_id),
        }
    }

    pub(crate) fn restore(schedule: &Schedule, execution: &ScheduleExecution) -> Self {
        let first_path_id = *schedule.train_paths().next().0.id();
        let mut disp = Self {
            status: DispatcherInternalStatus::new(first_path_id),
        };
        type E = ExecutionEventType;
        execution
            .events()
            .for_each(|event| match event.event_type() {
                E::SegmentStart { .. }
                | E::BufferStart { .. }
                | E::TimelineElementComplete { .. } => {
                    disp.progress(event.occurred_at(), schedule).unwrap();
                }
                _ => {} // statusを復元するためには不要なイベントなので無視する
            });

        disp
    }

    pub(crate) fn status(&self) -> &DispatcherInternalStatus {
        &self.status
    }

    pub(crate) fn progress(
        &mut self,
        now: DateTime<Utc>,
        schedule: &Schedule,
    ) -> Result<Vec<ExecutionEvent>, CoreDispatchError> {
        type S = DispatcherInternalStatus;
        let (new_status, deltas) = match &self.status {
            S::BeforeDeparture { next_path_id, .. } => {
                Self::progress_from_before_departure(*next_path_id, now, schedule)?
            }

            S::SegmentRunning {
                path_id,
                elem_id,
                segment_started_at,
                ..
            } => Self::progress_from_segment_running(*path_id, *elem_id, *segment_started_at, now)?,

            S::BufferRunning {
                path_id,
                elem_id,
                segment_started_at,
                buffer_started_at,
                ..
            } => Self::progress_from_buffer_running(
                *path_id,
                *elem_id,
                *segment_started_at,
                *buffer_started_at,
                now,
                schedule,
            )?,

            S::Finished => {
                return Err(InvalidOperationError::AlreadyFinished.into());
            }
        };

        self.status = new_status;

        Ok(deltas)
    }
    fn progress_from_before_departure(
        next_path_id: TrainPathId,
        now: DateTime<Utc>,
        schedule: &Schedule,
    ) -> Result<(DispatcherInternalStatus, Vec<ExecutionEvent>), CoreDispatchError> {
        let (next_path, first_elem) = {
            let next_path = find_train_path_from_id(schedule, next_path_id).ok_or(
                InvariantViolatedError::TrainPathRefBroken {
                    path_id: next_path_id,
                },
            )?;
            let first_elem = next_path.timeline_elements().next().0;
            (next_path, first_elem)
        };

        let event_delta = vec![ExecutionEvent::new(
            now,
            ExecutionEventType::SegmentStart {
                train_path_id: next_path_id,
                timeline_element_id: *first_elem.id(),
            },
        )];

        let new_status = DispatcherInternalStatus::SegmentRunning {
            path_id: *next_path.id(),
            elem_id: *first_elem.id(),
            segment_started_at: now,
        };
        Ok((new_status, event_delta))
    }

    fn progress_from_segment_running(
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<(DispatcherInternalStatus, Vec<ExecutionEvent>), CoreDispatchError> {
        if segment_started_at > now {
            return Err(InvalidOperationError::TimeConsistencyViolation {
                details: format!(
                    "segment_started_at ({segment_started_at}) is later than now ({now})"
                ),
            }
            .into());
        }

        let event_delta = vec![ExecutionEvent::new(
            now,
            ExecutionEventType::BufferStart {
                train_path_id: path_id,
                timeline_element_id: elem_id,
            },
        )];

        let new_status = DispatcherInternalStatus::BufferRunning {
            path_id,
            elem_id,
            segment_started_at,
            buffer_started_at: now,
        };
        Ok((new_status, event_delta))
    }

    fn progress_from_buffer_running(
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
        now: DateTime<Utc>,
        schedule: &Schedule,
    ) -> Result<(DispatcherInternalStatus, Vec<ExecutionEvent>), CoreDispatchError> {
        let next_elem = {
            let cur_path = find_train_path_from_id(schedule, path_id)
                .ok_or(InvariantViolatedError::TrainPathRefBroken { path_id })?;

            Self::find_next_elem(cur_path, elem_id)?
        };

        if segment_started_at > buffer_started_at
            || buffer_started_at > now
            || segment_started_at > now
        {
            return Err(InvalidOperationError::TimeConsistencyViolation {
                details: format!(
                  "segment_started_at ({segment_started_at}) is later than buffer_started_at ({buffer_started_at})"
                ),
            }
            .into());
        }

        let mut event_delta = vec![ExecutionEvent::new(
            now,
            ExecutionEventType::TimelineElementComplete {
                train_path_id: path_id,
                timeline_element_id: elem_id,
            },
        )];
        let new_status = match next_elem {
            Some(next_elem) => {
                event_delta.push(ExecutionEvent::new(
                    now,
                    ExecutionEventType::SegmentStart {
                        train_path_id: path_id,
                        timeline_element_id: *next_elem.id(),
                    },
                ));
                DispatcherInternalStatus::SegmentRunning {
                    path_id,
                    elem_id: *next_elem.id(),
                    segment_started_at: now,
                }
            }

            None => {
                let next_path = Self::find_next_path(schedule, Some(path_id))?;

                match next_path {
                    Some(next_path) => DispatcherInternalStatus::BeforeDeparture {
                        prev_path_id: Some(path_id),
                        next_path_id: *next_path.id(),
                    },
                    None => {
                        event_delta.push(ExecutionEvent::new(now, ExecutionEventType::Finish {}));
                        DispatcherInternalStatus::Finished {}
                    }
                }
            }
        };

        Ok((new_status, event_delta))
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
mod status_tests {

    use chrono::{DateTime, Duration, TimeZone, Utc};
    use nonempty_collections::NonEmptyIterator;
    use todorailway_types::TrainType;

    use crate::{
        dispatch_session::train_dispatcher::{
            dispatcher::TrainDispatcher, status::DispatcherInternalStatus,
        },
        models::{DraftSchedule, DraftTrainPathOrSpaceTime, Schedule, ValidatedSchedule},
    };

    fn base_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
    }
    fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
        base_time() + Duration::minutes(minutes)
    }
    fn set_up_schedule(path_num: usize, elem_num_for_each_path: usize) -> Schedule {
        let mut draft = DraftSchedule::new(base_time(), "test_schedule".to_string());
        for i in 0..path_num {
            draft.push_train_path_default();
            {
                let DraftTrainPathOrSpaceTime::TrainPath(path) =
                    draft.train_paths_mut().last().unwrap()
                else {
                    panic!("Expected TrainPath");
                };
                path.set_name(format!("path_{i}"));
                path.set_train_type(TrainType::LimitedExpress);

                for j in 0..elem_num_for_each_path {
                    path.push_elem_default();
                    {
                        let elem = path.timeline_elements_mut().last().unwrap();
                        elem.set_name(format!("elem_{i}_{j}"));
                    }
                }
            }
        }
        ValidatedSchedule::from_draft(&draft).unwrap().into()
    }

    #[test]
    fn start_from_before_first_path() {
        // given
        let schedule = set_up_schedule(1, 1);
        let first_path_id = *schedule.train_paths().next().0.id();

        // when
        let dispatcher = TrainDispatcher::new(&schedule);
        // then
        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDeparture {
                prev_path_id: None,
                next_path_id,
            } if next_path_id == first_path_id
        ));
    }

    #[test]
    fn progress_from_before_departure_to_segment_running() {
        // given
        let schedule = set_up_schedule(1, 1);
        let mut dispatcher = TrainDispatcher::new(&schedule);

        // when
        let result = dispatcher.progress(base_time_plus_minutes(20), &schedule);
        // then
        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::SegmentRunning { .. }
        ));
        assert!(result.is_ok());
        // 開始時の保存要求があるはず
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn progress_from_segment_running_to_buffer_running() {
        // given
        let schedule = set_up_schedule(1, 1);
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();

        // when
        let result = dispatcher.progress(base_time_plus_minutes(40), &schedule);
        // then
        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BufferRunning { .. }
        ));
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn progress_from_buffer_running_to_segment_running_if_more_elements_exist() {
        // given
        let schedule = set_up_schedule(1, 2);
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();
        dispatcher
            .progress(base_time_plus_minutes(40), &schedule)
            .unwrap();

        // when
        let result = dispatcher.progress(base_time_plus_minutes(60), &schedule);
        // then
        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::SegmentRunning { .. }
        ));
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn progress_from_buffer_running_to_finished_if_no_more_elements_and_no_more_paths() {
        // given
        let schedule = set_up_schedule(1, 1);
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();
        dispatcher
            .progress(base_time_plus_minutes(40), &schedule)
            .unwrap();

        // when
        let result = dispatcher.progress(base_time_plus_minutes(60), &schedule);

        // then
        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::Finished
        ));
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn progress_from_buffer_running_to_before_departure_if_no_more_elements_left_but_more_paths_exist(
    ) {
        // given
        let schedule = set_up_schedule(2, 1);
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();
        dispatcher
            .progress(base_time_plus_minutes(40), &schedule)
            .unwrap();

        // when
        let result = dispatcher.progress(base_time_plus_minutes(60), &schedule);
        // then
        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDeparture { .. }
        ));
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn progress_with_time_backward_returns_error() {
        // given
        let schedule = set_up_schedule(2, 1);
        let mut dispatcher = TrainDispatcher::new(&schedule);
        dispatcher
            .progress(base_time_plus_minutes(20), &schedule)
            .unwrap();

        // when
        let result = dispatcher.progress(base_time_plus_minutes(-15), &schedule);

        // then
        assert!(result.is_err());
    }
}
