use crate::{
    dispatch_session::{
        info::{actual::ActualDataMaterial, dispatcher_snapshot::DispatcherSnapshot},
        new_train_dispatcher::{command::TrainDispatchCommand, status::DispatcherInternalStatus},
    },
    error::{DispatcherError, ScheduleError},
    models::id::{ScheduleKey, TimelineElementId, TrainPathId},
    models::validated::{
        ValidatedSchedule, ValidatedTimeRange, ValidatedTimelineElement, ValidatedTrainPath,
    },
    CoreError,
};

#[derive(Debug, Clone)]
pub struct TrainDispatcher {
    schedule_key: ScheduleKey,
    status: DispatcherInternalStatus,
}

impl TrainDispatcher {
    pub fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            status: DispatcherInternalStatus::new(),
        }
    }

    pub(crate) fn snapshot(&self) -> DispatcherSnapshot {
        DispatcherSnapshot::new(self.schedule_key, self.status.clone())
    }

    pub fn apply(
        &mut self,
        command: TrainDispatchCommand,
        schedule: &ValidatedSchedule,
    ) -> Result<(DispatcherSnapshot, Vec<ActualDataMaterial>), CoreError> {
        let mut materials = Vec::<ActualDataMaterial>::new();

        match (&self.status, command) {
            (
                DispatcherInternalStatus::BeforeDepature { prev_path_id },
                TrainDispatchCommand::Start { now },
            ) => {
                let next_path = Self::find_next_path(schedule, *prev_path_id)?;
                let Some(next_path) = next_path else {
                    return Err(DispatcherError::InvariantViolated {
                        details:
                            "next_pathが無いにもかかわらず、適切にFinishedに遷移できていません。"
                                .to_string(),
                    }
                    .into());
                };

                let next_elem = next_path.find_first_timeline_element();

                self.status = DispatcherInternalStatus::Running {
                    cur_path_id: TrainPathId::new(*next_path.id()),
                    cur_elem_id: TimelineElementId::new(*next_elem.id()),
                    cur_elem_start: now,
                    prev_path_id: *prev_path_id,
                    prev_elem_id: None,
                };
            }
            (
                DispatcherInternalStatus::Running {
                    cur_path_id,
                    cur_elem_id,
                    cur_elem_start,
                    prev_path_id,
                    ..
                },
                TrainDispatchCommand::Next { now },
            ) => {
                let cur_path = schedule
                    .find_train_path_from_id(*cur_path_id.as_uuid())
                    .ok_or(ScheduleError::TrainPathNotFound {
                        path_id: *cur_path_id.as_uuid(),
                    })?;
                let next_elem = Self::find_next_elem(cur_path, *cur_elem_id)?;

                materials.push(ActualDataMaterial::TimelineElement {
                    element_id: *cur_elem_id,
                    range: ValidatedTimeRange::new(*cur_elem_start, now)?,
                });

                match next_elem {
                    Some(next_elem) => {
                        self.status = DispatcherInternalStatus::Running {
                            cur_path_id: *cur_path_id,
                            cur_elem_id: TimelineElementId::new(*next_elem.id()),
                            cur_elem_start: now,
                            prev_path_id: *prev_path_id,
                            prev_elem_id: Some(*cur_elem_id),
                        };
                    }

                    None => {
                        let next_path = Self::find_next_path(schedule, Some(*cur_path_id))?;

                        if next_path.is_some() {
                            self.status = DispatcherInternalStatus::BeforeDepature {
                                prev_path_id: Some(*cur_path_id),
                            }
                        } else {
                            self.status = DispatcherInternalStatus::Finished {};
                        }
                    }
                }
            }

            _ => return Err(DispatcherError::CommandIsNotSupportedInThisState.into()),
        };

        let snapshot = self.snapshot();

        Ok((snapshot, materials))
    }

    fn find_next_path(
        schedule: &ValidatedSchedule,
        prev_path_id: Option<TrainPathId>,
    ) -> Result<Option<&ValidatedTrainPath>, ScheduleError> {
        match prev_path_id {
            Some(id) => schedule.find_next_train_path_based_on_id(*id.as_uuid()),
            None => Ok(Some(schedule.find_first_train_path())),
        }
    }

    fn find_next_elem(
        path: &ValidatedTrainPath,
        prev_elem_id: TimelineElementId,
    ) -> Result<Option<&ValidatedTimelineElement>, ScheduleError> {
        path.find_next_timeline_element_based_on_id(*prev_elem_id.as_uuid())
    }
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, Utc};

    use crate::{
        dispatch_session::new_train_dispatcher::{
            command::TrainDispatchCommand, dispatcher::TrainDispatcher,
            status::DispatcherInternalStatus,
        },
        models::validated::ValidatedSchedule,
        test_fixture::fixtures::{schedule_1path_2elem_set, schedule_2path_each_1elem_set},
    };

    #[test]
    fn start_from_before_first_path() {
        let raw = schedule_1path_2elem_set();
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDepature { prev_path_id: None }
        ));

        dispatcher
            .apply(TrainDispatchCommand::Start { now: Utc::now() }, &schedule)
            .unwrap();

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::Running { .. }
        ));
    }

    #[test]
    fn next_moves_to_next_elem_and_emits_material() {
        let raw = schedule_1path_2elem_set();
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: Utc::now() }, &schedule)
            .unwrap();

        let result = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);

        assert!(result.is_ok());
    }

    #[test]
    fn next_on_last_elem_on_last_path_moves_to_finished_and_emits_material() {
        let raw = schedule_1path_2elem_set();
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: Utc::now() }, &schedule)
            .unwrap();

        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);
        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);
        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);
        let result = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::Finished,
        ));
        assert!(result.is_ok());
    }

    #[test]
    fn next_on_last_elem_moves_to_before_and_emits_material() {
        let raw = schedule_2path_each_1elem_set();
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: Utc::now() }, &schedule)
            .unwrap();

        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);
        let result = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDepature { .. },
        ));
        assert!(result.is_ok());
    }

    #[test]
    fn next_with_time_backward_returns_error() {
        let raw = schedule_2path_each_1elem_set();
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: Utc::now() }, &schedule)
            .unwrap();

        let result = dispatcher.apply(
            TrainDispatchCommand::Next {
                now: Utc::now() - Duration::hours(1),
            },
            &schedule,
        );

        assert!(result.is_err());
    }
}
/*
the trait bound `ValidatedSchedule: From<RawSchedule>` is not satisfied

the trait `TryFrom<todorailway_core::models::raw::RawSchedule>`
is not implemented for
`models::validated::schedule::ValidatedSchedule`

but trait `TryFrom<models::raw::RawSchedule>` is implemented for it


for that trait implementation, expected `models::raw::RawSchedule`, found `todorailway_core::models::raw::RawSchedule`


required for `todorailway_core::models::raw::RawSchedule` to implement `std::convert::Into<models::validated::schedule::ValidatedSchedule>`

required for `models::validated::schedule::ValidatedSchedule` to implement `std::convert::TryFrom<todorailway_core::models::raw::RawSchedule>`


the full name for the type has been written to 'C:\Users\rinos\RinosWinProjects\todorailway\target\debug\deps\todorailway_core-4a5d2ec997140662.long-type-500646944125144260.txt'
consider using `--verbose` to print the full type name to the console

*/
