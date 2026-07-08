use chrono::{DateTime, Utc};
use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::ScheduleKey;

use crate::models::{
    checked_mapping::CheckedScheduleMapping,
    domain::{task::Task, time::PositiveTimeDelta, train_path::TrainPath},
    RestoreError, ScheduleMapping,
};

#[derive(Debug, Clone)]
pub(crate) struct Schedule {
    key: ScheduleKey,
    name: String,
    note: Option<String>,
    is_archived: bool,
    start_time: DateTime<Utc>,
    train_paths: NEVec<TrainPath>,
    tasks: Vec<Task>,
    cached_duration: PositiveTimeDelta,
}

impl Schedule {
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

    pub(crate) fn train_paths(&self) -> Iter<'_, TrainPath> {
        self.train_paths.nonempty_iter()
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter()
    }

    pub(crate) fn cached_duration(&self) -> PositiveTimeDelta {
        self.cached_duration
    }
}

impl From<CheckedScheduleMapping> for Schedule {
    fn from(value: CheckedScheduleMapping) -> Self {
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
            cached_duration: value.cached_duration,
        }
    }
}

impl From<Schedule> for ScheduleMapping {
    fn from(value: Schedule) -> Self {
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
            cached_duration: value.cached_duration.as_time_delta(),
        }
    }
}

impl TryFrom<ScheduleMapping> for Schedule {
    type Error = crate::models::error::RestoreError;

    fn try_from(schedule: ScheduleMapping) -> Result<Self, Self::Error> {
        let train_paths = {
            let paths = schedule
                .train_paths
                .into_iter()
                .map(TryFrom::try_from)
                .collect::<Result<Vec<_>, _>>()?;

            NEVec::try_from_vec(paths).ok_or(RestoreError::EmptyTrainPaths)?
        };

        let cached_duration = PositiveTimeDelta::new(schedule.cached_duration)
            .ok_or(RestoreError::NotPositiveTimeDelta)?;

        Ok(Self {
            key: schedule.key,
            name: schedule.name,
            note: schedule.note,
            is_archived: schedule.is_archived,
            start_time: schedule.start_time,
            train_paths,
            tasks: schedule
                .tasks
                .into_iter()
                .map(TryFrom::try_from)
                .collect::<Result<Vec<_>, _>>()?,
            cached_duration,
        })
    }
}
