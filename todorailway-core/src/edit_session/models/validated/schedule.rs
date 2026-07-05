use chrono::{DateTime, Utc};

use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::ScheduleKey;
use validated::Validated;

use crate::edit_session::{
    models::validated::{
        error::ScheduleValidationError,
        schedule::{
            task::{DraftTaskWarning, ValidatedTask},
            train_path::{DraftTrainPathWarning, ValidatedTrainPath},
        },
    },
    DraftSchedule,
};

mod task;
mod timeline_element;
mod train_path;

#[derive(Debug, Clone)]
pub struct ValidatedSchedule {
    key: ScheduleKey,
    name: String,
    note: Option<String>,
    is_archived: bool,
    start_time: DateTime<Utc>,
    train_paths: NEVec<ValidatedTrainPath>,
    tasks: Vec<ValidatedTask>,
}
impl ValidatedSchedule {
    pub(crate) fn from_draft(draft: &DraftSchedule) -> Validated<Self, ScheduleValidationError> {
        let name = Validated::from(domain_rules::name_exists(draft.name().map(Into::into)));

        let start_time = Validated::from(domain_rules::start_time_exists(draft.start_time()));

        let train_paths = domain_rules::parse_train_paths(draft.train_paths().cloned());

        let tasks =
            domain_rules::parse_tasks(draft.tasks().cloned(), draft.train_paths().collect());

        let key = {
            let (id, ver) = draft.schedule_key();
            ScheduleKey::from_id_and_version(id, ver)
        };

        Validated::map4(
            name,
            start_time,
            train_paths,
            tasks,
            |name, start_time, train_paths, tasks| Self {
                key,
                name,
                note: draft.note().map(|n| n.to_string()),
                is_archived: draft.is_archived().unwrap_or(false),
                start_time,
                train_paths,
                tasks,
            },
        )
    }

    pub(crate) fn key(&self) -> &ScheduleKey {
        &self.key
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn is_archived(&self) -> bool {
        self.is_archived
    }
    pub(crate) fn start_time(&self) -> DateTime<Utc> {
        self.start_time
    }
    pub(crate) fn train_paths(&self) -> impl Iterator<Item = &ValidatedTrainPath> {
        // 学習メモ：イテレータを返すことで、内部のNEVecを隠蔽し、カプセル化を強固にすることができる。それに使い手からしてもVecにもNEVecにもcollectできるから便利。
        // impl Iterator<Item = T>という書き方は比較新西なもの。
        // ジェネリック型引数の部分で関連型を指定しているのですな。
        self.train_paths.iter()
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &ValidatedTask> {
        self.tasks.iter()
    }
}

mod domain_rules {
    use chrono::TimeDelta;
    use nonempty_collections::NonEmptyIterator;

    use crate::edit_session::{
        models::validated::time::ValidatedTimeDelta, DraftTask, DraftTrainPath,
        DraftTrainPathOrSpaceTime,
    };

    use super::*;
    pub(super) fn name_exists(name: Option<String>) -> Result<String, ScheduleValidationError> {
        name.ok_or(ScheduleValidationError::NotNamed)
    }
    pub(super) fn start_time_exists(
        start_time: Option<DateTime<Utc>>,
    ) -> Result<DateTime<Utc>, ScheduleValidationError> {
        start_time.ok_or(ScheduleValidationError::WithoutStartTime)
    }

    pub(super) fn parse_train_paths(
        train_paths: impl Iterator<Item = DraftTrainPathOrSpaceTime>,
    ) -> Validated<NEVec<ValidatedTrainPath>, ScheduleValidationError> {
        let mut previous_interval = TimeDelta::zero();
        let mut validateds = Vec::new();

        for (index, path_or_space) in train_paths.enumerate() {
            match path_or_space {
                DraftTrainPathOrSpaceTime::SpaceTime(td) => {
                    previous_interval += td;
                }
                DraftTrainPathOrSpaceTime::TrainPath(draft) => {
                    match accumulate_space_time(previous_interval, index) {
                        Ok(interval) => {
                            validateds.push(validate_train_path_item(&draft, interval, index));
                        }
                        Err(e) => {
                            // ValidatedTimeDeltaがマイナスの値になったらここに来る
                            validateds.push(Validated::from(Err(e)));
                        }
                    };
                    previous_interval = TimeDelta::zero();
                }
            }
        }

        let nevec_paths =
            match NEVec::try_from_vec(validateds).ok_or(ScheduleValidationError::EmptySchedule) {
                Ok(nevec) => nevec,
                Err(e) => return Validated::from(Err(e)),
            };

        transpose_validated_nevec(nevec_paths)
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
        index: usize,
    ) -> Validated<ValidatedTrainPath, ScheduleValidationError> {
        ValidatedTrainPath::from_draft(&draft, interval).map_err(|errs| {
            errs.into_nonempty_iter()
                .map(|e| ScheduleValidationError::TrainPath { index, source: e })
                .collect()
        })
    }

    pub(super) fn parse_tasks<'a>(
        tasks: impl Iterator<Item = DraftTask>,
        train_paths: Vec<&'a DraftTrainPathOrSpaceTime>,
    ) -> Validated<Vec<ValidatedTask>, ScheduleValidationError>
where {
        let mut validateds = Vec::new();

        for (index, draft) in tasks.enumerate() {
            let validated =
                match seg_ref_task_has_is_valid(&draft, index, train_paths.clone().into_iter()) {
                    Ok(()) => validate_task_item(&draft, index),
                    Err(e) => Validated::from(Err(e)),
                };
            validateds.push(validated);
        }

        let vec_tasks = validateds
            .into_iter()
            .collect::<Validated<Vec<ValidatedTask>, ScheduleValidationError>>();

        vec_tasks
    }

    fn seg_ref_task_has_is_valid<'a>(
        task: &DraftTask,
        index: usize,
        train_paths: impl Iterator<Item = &'a DraftTrainPathOrSpaceTime>,
    ) -> Result<(), ScheduleValidationError> {
        let seg_ref = match task.segment_id() {
            Some(seg_ref) => seg_ref,
            None => return Ok(()),
        };

        train_paths
            .filter_map(|p| match p {
                DraftTrainPathOrSpaceTime::TrainPath(p) => Some(p),
                DraftTrainPathOrSpaceTime::SpaceTime(_) => None,
            })
            .any(|p| p.timeline_elements().any(|e| e.segment().id() == *seg_ref))
            .then_some(())
            .ok_or_else(|| ScheduleValidationError::TaskHasInvalidSegmentId { index })
    }

    fn validate_task_item(
        draft: &DraftTask,
        index: usize,
    ) -> Validated<ValidatedTask, ScheduleValidationError> {
        ValidatedTask::from_draft(&draft).map_err(|errs| {
            errs.into_nonempty_iter()
                .map(|e| ScheduleValidationError::Task { index, source: e })
                .collect()
        })
    }
}

pub(crate) fn transpose_validated_nevec<T, E>(
    nevec: NEVec<Validated<T, E>>,
) -> Validated<NEVec<T>, E> {
    let (head_v, tail_iter) = nevec.into_nonempty_iter().next();

    let tail_v: Validated<Vec<T>, E> = tail_iter.collect();

    Validated::map2(head_v, tail_v, |head, tail| {
        let mut result = NEVec::new(head);
        result.extend(tail);
        result
    })
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftScheduleWarning {
    NotNamed,
    WithoutStartTime,
    EmptySchedule,
    SpaceTimeNotPositive {
        index: usize,
    },
    TrainPath {
        index: usize,
        details: DraftTrainPathWarning,
    },
    Task {
        index: usize,
        details: DraftTaskWarning,
    },
    TaskHasInvalidSegmentId {
        index: usize,
    },
}

impl From<ScheduleValidationError> for DraftScheduleWarning {
    fn from(err: ScheduleValidationError) -> Self {
        match err {
            ScheduleValidationError::NotNamed => Self::NotNamed,
            ScheduleValidationError::WithoutStartTime => Self::WithoutStartTime,
            ScheduleValidationError::EmptySchedule => Self::EmptySchedule,
            ScheduleValidationError::SpaceTimeNotPositive { index, .. } => {
                Self::SpaceTimeNotPositive { index }
            }
            ScheduleValidationError::TrainPath { index, source } => Self::TrainPath {
                index,
                details: source.into(),
            },
            ScheduleValidationError::Task { index, source } => Self::Task {
                index,
                details: source.into(),
            },
            ScheduleValidationError::TaskHasInvalidSegmentId { index } => {
                Self::TaskHasInvalidSegmentId { index }
            }
        }
    }
}

pub(crate) fn warnings_for_schedule(draft: &DraftSchedule) -> Vec<DraftScheduleWarning> {
    let result = ValidatedSchedule::from_draft(draft);
    match result {
        Validated::Good(_) => Vec::new(),
        Validated::Fail(errors) => errors.into_iter().map(DraftScheduleWarning::from).collect(),
    }
}

#[cfg(test)]
mod validation_tests;
