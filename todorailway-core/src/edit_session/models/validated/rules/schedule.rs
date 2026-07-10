pub(crate) mod domain {
    use chrono::{DateTime, TimeDelta, Utc};
    use nonempty_collections::NEVec;
    use todorailway_types::TimelineElementId;

    use crate::edit_session::{
        models::validated::{
            error::ScheduleValidationError,
            rules::utils::{ensure_non_empty, total_duration_is_invalid},
            schedule::{ValidatedTask, ValidatedTrainPath},
            time::ValidatedTimeDelta,
        },
        DraftTask, DraftTrainPath, DraftTrainPathOrSpaceTime, MEResult,
    };

    pub(crate) fn name_exists(name: Option<String>) -> Result<String, ScheduleValidationError> {
        name.ok_or(ScheduleValidationError::NotNamed)
    }
    pub(crate) fn start_time_exists(
        start_time: Option<DateTime<Utc>>,
    ) -> Result<DateTime<Utc>, ScheduleValidationError> {
        start_time.ok_or(ScheduleValidationError::WithoutStartTime)
    }

    pub(crate) fn parse_train_paths<'a>(
        train_paths: impl Iterator<Item = &'a DraftTrainPathOrSpaceTime>,
        start_time: DateTime<Utc>,
    ) -> MEResult<NEVec<ValidatedTrainPath>, ScheduleValidationError> {
        let mut previous_interval = TimeDelta::zero();
        let mut accum_duration_from_start = TimeDelta::zero();
        let mut validateds = Vec::new();

        train_paths.enumerate().for_each(|(index, path_or_space)| {
            match path_or_space {
                DraftTrainPathOrSpaceTime::SpaceTime(td) => {
                    previous_interval += *td;
                }
                DraftTrainPathOrSpaceTime::TrainPath(draft) => {
                    let validated = match accumulate_space_time(previous_interval, index) {
                        Ok(interval) => {
                            let path_start_time = {
                                // 前のTrainPathとの間隔を加算する
                                accum_duration_from_start += previous_interval;

                                // TrainPathの開始時刻を計算する
                                let next_start_at = start_time + accum_duration_from_start;

                                // TrainPathの所要時間を加算する
                                accum_duration_from_start += draft.duration();

                                next_start_at
                            };

                            validate_train_path_item(draft, interval, path_start_time, index)
                        }
                        Err(e) => {
                            // ValidatedTimeDeltaがマイナスならエラー
                            Err(e)
                        }
                    };
                    validateds.push(validated);
                    previous_interval = TimeDelta::zero();
                }
            }
        });

        ensure_non_empty(validateds, ScheduleValidationError::EmptySchedule)
    }

    fn accumulate_space_time(
        previous_interval: TimeDelta,
        index: usize,
    ) -> Result<Option<ValidatedTimeDelta>, ScheduleValidationError> {
        // TrainPath同士のintervalは0でもいい。0の場合は「intervalが0」ではなく、「intervalがない」として扱う。
        let interval = if previous_interval == TimeDelta::zero() {
            None
        } else {
            match ValidatedTimeDelta::new(previous_interval) {
                Ok(interval) => Some(interval),
                Err(e) => {
                    return Err(ScheduleValidationError::SpaceTimeNotPositive { source: e, index });
                }
            }
        };
        Ok(interval)
    }

    fn validate_train_path_item(
        draft: &DraftTrainPath,
        interval: Option<ValidatedTimeDelta>,
        cached_start_time: DateTime<Utc>,
        index: usize,
    ) -> Result<ValidatedTrainPath, ScheduleValidationError> {
        ValidatedTrainPath::from_draft(draft, interval, cached_start_time)
            .ok()
            .map_err(|errs| ScheduleValidationError::TrainPath {
                index,
                source: errs.into(),
            })
    }

    pub(crate) fn duration_is_invalid<'a>(
        train_paths: impl Iterator<Item = &'a DraftTrainPathOrSpaceTime>,
    ) -> Result<ValidatedTimeDelta, ScheduleValidationError> {
        total_duration_is_invalid(
            train_paths.map(|p| match p {
                DraftTrainPathOrSpaceTime::TrainPath(p) => p.duration(),
                DraftTrainPathOrSpaceTime::SpaceTime(d) => *d,
            }),
            ScheduleValidationError::InvalidScheduleDuration,
        )
    }

    pub(crate) fn parse_tasks(
        tasks: impl Iterator<Item = DraftTask>,
        segment_ids: &[TimelineElementId],
        // 学習メモ：今回の実装でIterを使用すると、ループごとにiterをcloneすることになるので、無理にIteratorを使わずにスライスをもらってからそれを各ループで不変参照したほうが筋が通る。意図が明確になる。
    ) -> MEResult<Vec<ValidatedTask>, ScheduleValidationError> {
        let mut validateds = Vec::new();

        for (index, draft) in tasks.enumerate() {
            let validated = match ensure_task_segment_id_exists(&draft, index, segment_ids) {
                Ok(()) => validate_task_item(&draft, index),
                Err(e) => Err(e),
            };
            validateds.push(validated);
        }

        {
            // transpose Vec<Result<T, E>> to Result<Vec<T>, Vec<E>>
            let mut oks = Vec::new();
            let mut errs = Vec::new();

            for item in validateds {
                match item {
                    Ok(val) => oks.push(val),
                    Err(e) => errs.push(e),
                }
            }
            if let Some(errs) = NEVec::try_from_vec(errs) {
                Err(errs.into())
            } else {
                Ok(oks)
            }
        }
    }

    fn ensure_task_segment_id_exists(
        task: &DraftTask,
        index: usize,
        segment_ids: &[TimelineElementId],
    ) -> Result<(), ScheduleValidationError> {
        let seg_ref = match task.element_id() {
            Some(seg_ref) => seg_ref,
            None => return Ok(()),
        };

        if segment_ids.contains(seg_ref) {
            Ok(())
        } else {
            Err(ScheduleValidationError::TaskHasInvalidSegmentId { index })
        }
    }

    fn validate_task_item(
        draft: &DraftTask,
        index: usize,
    ) -> Result<ValidatedTask, ScheduleValidationError> {
        ValidatedTask::from_draft(draft)
            .ok()
            .map_err(|errs| ScheduleValidationError::Task {
                index,
                source: errs.into(),
            })
    }
}

pub(crate) mod template {
    use chrono::{NaiveTime, TimeDelta};
    use nonempty_collections::NEVec;

    use crate::edit_session::{
        models::validated::{
            rules::utils::{ensure_non_empty, total_duration_is_invalid},
            time::ValidatedTimeDelta,
        },
        MEResult, TemplateScheduleValidationError, TemplateTrainPathOrSpaceTimeForDraft,
        ValidatedTemplateTrainPathOrSpaceTime,
    };

    pub(crate) fn name_exists(
        name: Option<String>,
    ) -> Result<String, TemplateScheduleValidationError> {
        name.ok_or(TemplateScheduleValidationError::NotNamed)
    }
    pub(crate) fn start_time_exists(
        start_time: Option<NaiveTime>,
    ) -> Result<NaiveTime, TemplateScheduleValidationError> {
        start_time.ok_or(TemplateScheduleValidationError::WithoutStartTime)
    }

    pub(crate) fn parse_train_paths<'a>(
        train_paths: impl Iterator<Item = &'a TemplateTrainPathOrSpaceTimeForDraft>,
    ) -> MEResult<NEVec<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError>
    {
        let validateds = train_paths
            .enumerate()
            .map(|(i, p)| validate_train_path(p.clone(), i))
            .collect::<Vec<_>>();

        ensure_non_empty(validateds, TemplateScheduleValidationError::EmptySchedule)
    }

    fn validate_train_path(
        path: TemplateTrainPathOrSpaceTimeForDraft,
        index: usize,
    ) -> Result<ValidatedTemplateTrainPathOrSpaceTime, TemplateScheduleValidationError> {
        match path {
            TemplateTrainPathOrSpaceTimeForDraft::TrainPath(p) => {
                Ok(ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p))
            }
            TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration) => {
                ValidatedTimeDelta::new(duration)
                    .map(ValidatedTemplateTrainPathOrSpaceTime::SpaceTime)
                    .map_err(TemplateScheduleValidationError::SpaceTimeNotPositive)
            }
            TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(id) => {
                Err(TemplateScheduleValidationError::TrainPathNotFound {
                    train_path_id: id,
                    index,
                })
            }
        }
    }

    pub(crate) fn duration_is_invalid<'a>(
        train_paths: impl Iterator<Item = &'a TemplateTrainPathOrSpaceTimeForDraft>,
    ) -> Result<ValidatedTimeDelta, TemplateScheduleValidationError> {
        total_duration_is_invalid(
            train_paths.map(|p| match p {
                TemplateTrainPathOrSpaceTimeForDraft::TrainPath(p) => p.duration().as_time_delta(),
                TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(d) => *d,
                TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(_) => TimeDelta::zero(),
            }),
            TemplateScheduleValidationError::InvalidScheduleDuration,
        )
    }
}
