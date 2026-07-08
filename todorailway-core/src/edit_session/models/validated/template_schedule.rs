use chrono::NaiveTime;
use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::TemplateScheduleId;
use validated::Validated::{self, Fail, Good};

use crate::edit_session::{
    models::{validated::time::ValidatedTimeDelta, TemplateScheduleValidationError},
    CheckedTemplateScheduleMapping, CheckedTemplateTrainPathOrSpaceTimeMapping,
    DraftTemplateSchedule, FromMEReult, TemplateSchedule, TemplateTrainPath,
    TemplateTrainPathOrSpaceTime,
};

use super::rules::schedule::template as rules;

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ValidatedTemplateSchedule {
    id: TemplateScheduleId,
    name: String,
    note: Option<String>,
    start_time: NaiveTime,
    train_paths: NEVec<ValidatedTemplateTrainPathOrSpaceTime>,
    cached_duration: ValidatedTimeDelta,
}

impl ValidatedTemplateSchedule {
    pub(crate) fn from_draft(
        draft: &DraftTemplateSchedule,
    ) -> Validated<Self, TemplateScheduleValidationError> {
        let name_and_start_time_exist = {
            let name = Validated::from(rules::name_exists(draft.name().map(Into::into)));

            let start_time = Validated::from(rules::start_time_exists(draft.start_time()));

            Validated::map2(name, start_time, |name, start_time| (name, start_time))
        };
        let validated_train_paths_and_duration = {
            let train_paths =
                Validated::from_meresult(rules::parse_train_paths(draft.train_paths()));

            let duration = Validated::from(rules::duration_is_invalid(draft.train_paths()));

            Validated::map2(train_paths, duration, |train_paths, duration| {
                (train_paths, duration)
            })
        };

        Validated::map2(
            name_and_start_time_exist,
            validated_train_paths_and_duration,
            |(name, start_time), (paths, duration)| Self {
                id: draft.schedule_id().unwrap_or(TemplateScheduleId::new_v4()),
                name,
                note: draft.note().map(|n| n.to_string()),
                start_time,
                train_paths: paths,
                cached_duration: duration,
            },
        )
    }

    pub(crate) fn id(&self) -> TemplateScheduleId {
        self.id
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    pub(crate) fn start_time(&self) -> NaiveTime {
        self.start_time
    }
    pub(crate) fn train_paths(
        &self,
    ) -> impl Iterator<Item = &ValidatedTemplateTrainPathOrSpaceTime> {
        self.train_paths.iter()
    }
}

impl From<ValidatedTemplateSchedule> for CheckedTemplateScheduleMapping {
    fn from(value: ValidatedTemplateSchedule) -> Self {
        Self {
            id: value.id,
            name: value.name,
            note: value.note,
            start_time: value.start_time,
            train_paths: value
                .train_paths
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            cached_duration: value.cached_duration.into(),
        }
    }
}
impl From<ValidatedTemplateSchedule> for TemplateSchedule {
    fn from(value: ValidatedTemplateSchedule) -> Self {
        let map = CheckedTemplateScheduleMapping::from(value);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ValidatedTemplateTrainPathOrSpaceTime {
    TrainPath(TemplateTrainPath),
    SpaceTime(ValidatedTimeDelta),
}

impl From<ValidatedTemplateTrainPathOrSpaceTime> for CheckedTemplateTrainPathOrSpaceTimeMapping {
    fn from(validated: ValidatedTemplateTrainPathOrSpaceTime) -> Self {
        match validated {
            ValidatedTemplateTrainPathOrSpaceTime::TrainPath(train_path) => {
                Self::TrainPath(train_path)
            }
            ValidatedTemplateTrainPathOrSpaceTime::SpaceTime(duration) => {
                Self::SpaceTime(duration.into())
            }
        }
    }
}
impl From<ValidatedTemplateTrainPathOrSpaceTime> for TemplateTrainPathOrSpaceTime {
    fn from(validated: ValidatedTemplateTrainPathOrSpaceTime) -> Self {
        let map = CheckedTemplateTrainPathOrSpaceTimeMapping::from(validated);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTemplateScheduleWarning {
    NotNamed,
    EmptySchedule,
    DeletedTrainPath,
    InvalidScheduleDuration,
    SpaceTimeNotPositive,
    WithoutStartTime,
}
impl From<TemplateScheduleValidationError> for DraftTemplateScheduleWarning {
    fn from(err: TemplateScheduleValidationError) -> Self {
        match err {
            TemplateScheduleValidationError::NotNamed => Self::NotNamed,
            TemplateScheduleValidationError::EmptySchedule => Self::EmptySchedule,
            TemplateScheduleValidationError::TrainPathNotFound { .. } => Self::DeletedTrainPath,
            TemplateScheduleValidationError::InvalidScheduleDuration(_) => {
                Self::InvalidScheduleDuration
            }
            TemplateScheduleValidationError::WithoutStartTime => Self::WithoutStartTime,
            TemplateScheduleValidationError::SpaceTimeNotPositive(_) => Self::SpaceTimeNotPositive,
        }
    }
}

pub(crate) fn warnings_for_template_schedule(
    draft: &DraftTemplateSchedule,
) -> Vec<DraftTemplateScheduleWarning> {
    let result = ValidatedTemplateSchedule::from_draft(draft);
    match result {
        Good(_) => Vec::new(),
        Fail(errors) => errors
            .into_iter()
            .map(DraftTemplateScheduleWarning::from)
            .collect(),
    }
}

#[cfg(test)]
mod _test_schedule;
