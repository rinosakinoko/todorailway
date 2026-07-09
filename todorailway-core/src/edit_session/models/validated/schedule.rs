use chrono::{DateTime, Utc};

use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::ScheduleKey;
use validated::Validated;

use crate::{
    edit_session::{
        models::validated::{error::ScheduleValidationError, time::ValidatedTimeDelta},
        DraftSchedule, FromMEReult,
    },
    models::{checked_mapping::CheckedScheduleMapping, Schedule},
};

use super::rules::schedule::domain as rules;

mod task;
mod timeline_element;
mod train_path;

pub use task::{DraftTaskWarning, ValidatedTask};
pub use timeline_element::DraftTimelineElementWarning;
pub(crate) use timeline_element::ValidatedTimelineElement;
pub use train_path::{DraftTrainPathWarning, ValidatedTrainPath};

#[derive(Debug, Clone)]
pub struct ValidatedSchedule {
    key: ScheduleKey,
    name: String,
    note: Option<String>,
    is_archived: bool,
    start_time: DateTime<Utc>,
    train_paths: NEVec<ValidatedTrainPath>,
    tasks: Vec<ValidatedTask>,
    cached_duration: ValidatedTimeDelta,
}
impl ValidatedSchedule {
    pub(crate) fn from_draft(draft: &DraftSchedule) -> Validated<Self, ScheduleValidationError> {
        let name_and_start_time_exist = {
            let name = Validated::from(rules::name_exists(draft.name().map(Into::into)));

            let start_time = Validated::from(rules::start_time_exists(draft.start_time()));

            Validated::map2(name, start_time, |name, start_time| (name, start_time))
        };

        let validated_train_paths_and_duration_and_tasks = {
            let train_paths =
                Validated::from_meresult(rules::parse_train_paths(draft.train_paths()));

            let duration = Validated::from(rules::duration_is_invalid(draft.train_paths()));

            let tasks = Validated::from_meresult(rules::parse_tasks(
                draft.tasks().cloned(),
                &draft.element_ids().collect::<Vec<_>>(),
            ));

            Validated::map3(
                train_paths,
                duration,
                tasks,
                |train_paths, duration, tasks| (train_paths, duration, tasks),
            )
        };

        let key = {
            let (id, ver) = draft.schedule_key();
            ScheduleKey::from_id_and_version(id, ver)
        };

        Validated::map2(
            name_and_start_time_exist,
            validated_train_paths_and_duration_and_tasks,
            |(name, start_time), (train_paths, duration, tasks)| Self {
                key,
                name,
                note: draft.note().map(|n| n.to_string()),
                is_archived: draft.is_archived().unwrap_or(false),
                start_time,
                train_paths,
                tasks,
                cached_duration: duration,
            },
        )
    }
}

impl From<ValidatedSchedule> for CheckedScheduleMapping {
    fn from(value: ValidatedSchedule) -> Self {
        Self {
            key: value.key,
            name: value.name,
            note: value.note,
            is_archived: value.is_archived,
            start_time: value.start_time,
            train_paths: value
                .train_paths
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            tasks: value.tasks.into_iter().map(Into::into).collect(),
            cached_duration: value.cached_duration.into(),
        }
    }
}
impl From<ValidatedSchedule> for Schedule {
    fn from(value: ValidatedSchedule) -> Self {
        let map = CheckedScheduleMapping::from(value);
        map.into()
    }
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
        details: NEVec<DraftTrainPathWarning>,
    },
    Task {
        index: usize,
        details: NEVec<DraftTaskWarning>,
    },
    TaskHasInvalidSegmentId {
        index: usize,
    },
    InvalidScheduleDuration,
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
                details: source
                    .into_nevec()
                    .into_nonempty_iter()
                    .map(Into::into)
                    .collect(),
            },
            ScheduleValidationError::Task { index, source } => Self::Task {
                index,
                details: source
                    .into_nevec()
                    .into_nonempty_iter()
                    .map(Into::into)
                    .collect(),
            },
            ScheduleValidationError::TaskHasInvalidSegmentId { index } => {
                Self::TaskHasInvalidSegmentId { index }
            }
            ScheduleValidationError::InvalidScheduleDuration(_) => Self::InvalidScheduleDuration,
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
mod _test_schedule;

#[cfg(test)]
mod _test_task;

#[cfg(test)]
mod _test_train_path;

#[cfg(test)]
mod _test_timeline_element;
