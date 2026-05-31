use chrono::{DateTime, Utc};

use crate::{
    dispatch_session::{
        dto::{actual::CoreActualDataDelta, dispatcher_snapshot::CoreDispatcherSnapshot},
        error::InvariantViolatedError,
        train_dispatcher::{command::TrainDispatchCommand, status::DispatcherInternalStatus},
        DispatchError,
    },
    models::validated::{
        ValidatedModelError, ValidatedSchedule, ValidatedTimeRange, ValidatedTimelineElement,
        ValidatedTrainPath,
    },
};
use todorailway_types::{ScheduleKey, TimelineElementId, TrainPathId};

#[derive(Debug, Clone)]
pub(crate) struct TrainDispatcher {
    schedule_key: ScheduleKey,
    status: DispatcherInternalStatus,
}

impl TrainDispatcher {
    pub(crate) fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            status: DispatcherInternalStatus::new(),
        }
    }

    pub(crate) fn restore(snapshot: CoreDispatcherSnapshot) -> Self {
        Self {
            schedule_key: *snapshot.schedule_key(),
            status: DispatcherInternalStatus::restore(snapshot),
        }
    }

    pub(crate) fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    pub(crate) fn snapshot(&self) -> CoreDispatcherSnapshot {
        CoreDispatcherSnapshot::from(self.schedule_key, self.status.clone())
    }

    /// ## Errors
    /// - BeforeDeparture以外の状態で呼び出すと、DispatcherError::CommandIsNotSupportedInThisStateを返す。
    /// - それ以外のエラーが返ってきたら、深刻なエラーなのでアプリを再起動
    pub(crate) fn start(
        &mut self,
        now: DateTime<Utc>,
        schedule: &ValidatedSchedule,
    ) -> Result<(CoreDispatcherSnapshot, Vec<CoreActualDataDelta>), DispatchError> {
        self.apply(TrainDispatchCommand::Start { now }, schedule)
    }
    /// ## Errors
    /// - Running以外の状態で呼び出すと、DispatcherError::CommandIsNotSupportedInThisStateを返す。
    /// - それ以外のエラーが返ってきたら、深刻なエラーなのでアプリを再起動。
    pub(crate) fn next(
        &mut self,
        now: DateTime<Utc>,
        schedule: &ValidatedSchedule,
    ) -> Result<(CoreDispatcherSnapshot, Vec<CoreActualDataDelta>), DispatchError> {
        self.apply(TrainDispatchCommand::Next { now }, schedule)
    }

    /// ## Errors
    /// - NextPathが見つからないのにFinishedに遷移していないことが確認されたら`Dispatcher::Error::InvariantViolated`を返す。`next_on_last_elem_on_last_path_moves_to_finished_and_emits_material`でテストしているので、テストが通っているならこのエラーは発生しないとかんがえてもろて。もしこのエラーが発生したら、apply関数以外でstatusを変更している可能性が高いので要注意。
    /// - その他、scheduleに存在しないpath_idやelement_idを参照している場合はScheduleError::TrainPathRefBrokenやScheduleError::TimelineElementRefBrokenを返す。ただし、dispatcherSessionの初期化時に整合性チェックをしているのでエラーになることは無いと考えていい。もしエラーが発生したら、DispatcherSessionの初期化時の整合性チェックに問題がある、またはScheduleを途中で書き換えている可能性が高いので要注意。
    /// - コマンドが現在の状態でサポートされていない場合は、DispatcherError::CommandIsNotSupportedInThisStateを返す。
    fn apply(
        &mut self,
        command: TrainDispatchCommand,
        schedule: &ValidatedSchedule,
    ) -> Result<(CoreDispatcherSnapshot, Vec<CoreActualDataDelta>), DispatchError> {
        let mut deltas = Vec::<CoreActualDataDelta>::new();

        match (&self.status, command) {
            (
                DispatcherInternalStatus::BeforeDeparture { prev_path_id },
                TrainDispatchCommand::Start { now },
            ) => {
                // find_next_pathは、prev_path_idが孤児であればエラー。
                // ただし、dispatcherSessionの初期化時に整合性チェックをしているのでエラーになることは無いと考えていい。もしエラーが発生したら、DispatcherSessionの初期化時の整合性チェックに問題がある、またはScheduleを途中で書き換えている可能性が高いので要注意。
                let next_path = Self::find_next_path(schedule, *prev_path_id)?;
                let Some(next_path) = next_path else {
                    return Err(InvariantViolatedError::InvalidDispatcherState {
                        details:
                            "next_pathが無いにもかかわらず、適切にFinishedに遷移できていません。"
                                .to_string(),
                    }
                    .into());
                };

                let next_elem = next_path.find_first_timeline_element();

                self.status = DispatcherInternalStatus::Running {
                    path_id: *next_path.id(),
                    elem_id: *next_elem.id(),
                    elem_start: now,
                };
            }
            (
                DispatcherInternalStatus::Running {
                    path_id,
                    elem_id,
                    elem_start,
                    ..
                },
                TrainDispatchCommand::Next { now },
            ) => {
                let cur_path = schedule
                    .find_train_path_from_id(*path_id)
                    .ok_or(InvariantViolatedError::TrainPathRefBroken { path_id: *path_id })?;
                let next_elem = Self::find_next_elem(cur_path, *elem_id)?;

                deltas.push(CoreActualDataDelta::TimelineElement {
                    element_id: *elem_id,
                    range: ValidatedTimeRange::new(*elem_start, now).map_err(|e| {
                        InvariantViolatedError::InvalidCoreActualData {
                            details: e.to_string(),
                            source: Some(Box::new(e)),
                        }
                    })?,
                });

                match next_elem {
                    Some(next_elem) => {
                        self.status = DispatcherInternalStatus::Running {
                            path_id: *path_id,
                            elem_id: *next_elem.id(),
                            elem_start: now,
                        };
                    }

                    None => {
                        let next_path = Self::find_next_path(schedule, Some(*path_id))?;

                        if next_path.is_some() {
                            self.status = DispatcherInternalStatus::BeforeDeparture {
                                prev_path_id: Some(*path_id),
                            }
                        } else {
                            self.status = DispatcherInternalStatus::Finished {};
                        }
                    }
                }
            }

            (status, command) => {
                return Err(DispatchError::NotSupportedCommand {
                    command: format!("{:?}", command),
                    status: format!("{:?}", status),
                })
            }
        };

        let snapshot = self.snapshot();

        Ok((snapshot, deltas))
    }

    fn find_next_path(
        schedule: &ValidatedSchedule,
        prev_path_id: Option<TrainPathId>,
    ) -> Result<Option<&ValidatedTrainPath>, InvariantViolatedError> {
        match prev_path_id {
            Some(id) => schedule.find_next_train_path_based_on_id(id).map_err(|e| {
                debug_assert!(
                    matches!(e, ValidatedModelError::NotFoundInScheduleError(_)),
                    "unexpected validated model error in dispatcher::find_next_path: {e}"
                );
                InvariantViolatedError::TrainPathRefBroken { path_id: id }
            }),
            None => Ok(Some(schedule.find_first_train_path())),
        }
    }

    fn find_next_elem(
        path: &ValidatedTrainPath,
        prev_elem_id: TimelineElementId,
    ) -> Result<Option<&ValidatedTimelineElement>, InvariantViolatedError> {
        path.find_next_timeline_element_based_on_id(prev_elem_id)
            .map_err(|e| {
                debug_assert!(
                    matches!(e, ValidatedModelError::NotFoundInScheduleError(_)),
                    "unexpected validated model error in dispatcher::find_next_path: {e}"
                );
                InvariantViolatedError::TimelineElementRefBroken {
                    element_id: prev_elem_id,
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, Utc};

    use crate::{
        dispatch_session::train_dispatcher::{
            command::TrainDispatchCommand, dispatcher::TrainDispatcher,
            status::DispatcherInternalStatus,
        },
        models::validated::ValidatedSchedule,
        test_fixture::raw::{schedule_1path_2elem_set, schedule_2path_each_1elem_set},
    };

    fn base_time() -> DateTime<Utc> {
        Utc::now()
    }

    #[test]
    fn start_from_before_first_path() {
        let raw = schedule_1path_2elem_set(base_time());
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::BeforeDeparture { prev_path_id: None }
        ));

        dispatcher
            .apply(TrainDispatchCommand::Start { now: base_time() }, &schedule)
            .unwrap();

        assert!(matches!(
            dispatcher.status,
            DispatcherInternalStatus::Running { .. }
        ));
    }

    #[test]
    fn next_moves_to_next_elem_and_emits_material() {
        let raw = schedule_1path_2elem_set(base_time());
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: base_time() }, &schedule)
            .unwrap();

        let result = dispatcher.apply(TrainDispatchCommand::Next { now: Utc::now() }, &schedule);

        assert!(result.is_ok());
        assert!(!result.unwrap().1.is_empty());
    }

    #[test]
    fn next_on_last_elem_on_last_path_moves_to_finished_and_emits_material() {
        let raw = schedule_1path_2elem_set(base_time());
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: base_time() }, &schedule)
            .unwrap();

        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: base_time() }, &schedule);
        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: base_time() }, &schedule);
        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: base_time() }, &schedule);
        let result = dispatcher.apply(TrainDispatchCommand::Next { now: base_time() }, &schedule);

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
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: base_time() }, &schedule)
            .unwrap();

        let _ = dispatcher.apply(TrainDispatchCommand::Next { now: base_time() }, &schedule);
        let result = dispatcher.apply(TrainDispatchCommand::Next { now: base_time() }, &schedule);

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
        let schedule: ValidatedSchedule = raw.try_into().unwrap();
        let mut dispatcher = TrainDispatcher::new(*schedule.key());
        dispatcher
            .apply(TrainDispatchCommand::Start { now: base_time() }, &schedule)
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
