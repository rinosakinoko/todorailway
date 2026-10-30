use chrono::NaiveTime;
use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::TemplateScheduleId;

use crate::models::{
    error::RestoreError, CheckedTemplateScheduleMapping,
    CheckedTemplateTrainPathOrSpaceTimeMapping, PositiveTimeDelta, TemplateSchedulePersistMap,
    TemplateScheduleRestoreMap, TemplateTrainPath, TemplateTrainPathOrSpaceTimePersistMap,
    TemplateTrainPathOrSpaceTimeRestoreMap,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateSchedule {
    id: TemplateScheduleId,
    name: String,
    note: Option<String>,
    start_time: NaiveTime,
    train_paths: NEVec<TemplateTrainPathOrSpaceTime>,
    cached_duration: PositiveTimeDelta,
}
impl TemplateSchedule {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn start_time(&self) -> NaiveTime {
        self.start_time
    }
    pub(crate) fn train_paths(&self) -> Iter<'_, TemplateTrainPathOrSpaceTime> {
        self.train_paths.nonempty_iter()
    }
}
impl From<CheckedTemplateScheduleMapping> for TemplateSchedule {
    fn from(checked_schedule: CheckedTemplateScheduleMapping) -> Self {
        Self {
            id: checked_schedule.id,
            name: checked_schedule.name,
            note: checked_schedule.note,
            start_time: checked_schedule.start_time,
            train_paths: checked_schedule
                .train_paths
                .into_nonempty_iter()
                .map(|mapping| mapping.into())
                .collect(),
            cached_duration: checked_schedule.cached_duration,
        }
    }
}
impl From<TemplateSchedule> for TemplateSchedulePersistMap {
    fn from(schedule: TemplateSchedule) -> Self {
        Self {
            id: schedule.id,
            name: schedule.name,
            note: schedule.note,
            start_time: schedule.start_time,
            train_paths: schedule
                .train_paths
                .into_nonempty_iter()
                .map(|train_path| train_path.into())
                .collect(),
            cached_duration: schedule.cached_duration.as_time_delta(),
        }
    }
}

impl TryFrom<TemplateScheduleRestoreMap> for TemplateSchedule {
    type Error = RestoreError;

    fn try_from(restore_map: TemplateScheduleRestoreMap) -> Result<Self, Self::Error> {
        let train_paths = {
            let paths = restore_map
                .train_paths
                .into_iter()
                .map(TemplateTrainPathOrSpaceTime::try_from)
                .collect::<Result<Vec<_>, _>>()?;

            NEVec::try_from_vec(paths).ok_or(RestoreError::EmptySchedule)?
        };

        let duration = PositiveTimeDelta::new(restore_map.cached_duration).ok_or(
            RestoreError::NotPositiveTimeDelta {
                details: format!(
                    "cached duration in TemplateScheduleRestoreMap is not positive: {}",
                    restore_map.cached_duration
                ),
            },
        )?;

        Ok(Self {
            id: restore_map.id,
            name: restore_map.name,
            note: restore_map.note,
            start_time: restore_map.start_time,
            train_paths,
            cached_duration: duration,
        })
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum TemplateTrainPathOrSpaceTime {
    TrainPath(TemplateTrainPath),
    SpaceTime(PositiveTimeDelta),
}
impl From<CheckedTemplateTrainPathOrSpaceTimeMapping> for TemplateTrainPathOrSpaceTime {
    fn from(checked_train_path: CheckedTemplateTrainPathOrSpaceTimeMapping) -> Self {
        match checked_train_path {
            CheckedTemplateTrainPathOrSpaceTimeMapping::TrainPath(train_path) => {
                Self::TrainPath(train_path)
            }
            CheckedTemplateTrainPathOrSpaceTimeMapping::SpaceTime(duration) => {
                Self::SpaceTime(duration)
            }
        }
    }
}
impl From<TemplateTrainPathOrSpaceTime> for TemplateTrainPathOrSpaceTimePersistMap {
    fn from(train_path: TemplateTrainPathOrSpaceTime) -> Self {
        match train_path {
            TemplateTrainPathOrSpaceTime::TrainPath(train_path) => {
                Self::TrainPath(train_path.into())
            }
            TemplateTrainPathOrSpaceTime::SpaceTime(duration) => {
                Self::SpaceTime(duration.as_time_delta())
            }
        }
    }
}
impl TryFrom<TemplateTrainPathOrSpaceTimeRestoreMap> for TemplateTrainPathOrSpaceTime {
    type Error = RestoreError;

    fn try_from(restore_map: TemplateTrainPathOrSpaceTimeRestoreMap) -> Result<Self, Self::Error> {
        type T = TemplateTrainPathOrSpaceTimeRestoreMap;
        match restore_map {
            T::TrainPath(train_path) => {
                let train_path = TemplateTrainPath::try_from(train_path)?;
                Ok(Self::TrainPath(train_path))
            }
            T::SpaceTime(duration) => {
                let duration =
                    PositiveTimeDelta::new(duration).ok_or(RestoreError::NotPositiveTimeDelta {
                        details: format!("SpaceTime duration is not positive: {}", duration),
                    })?;
                Ok(Self::SpaceTime(duration))
            }
            T::DeletedTrainPath(id) => Err(RestoreError::DeletedTrainPath { id }),
        }
    }
}
