use chrono::{NaiveTime, TimeDelta};
use nonempty_collections::NEVec;
use todorailway_types::TemplateScheduleId;
use validated::Validated::{self, Fail, Good};

use crate::edit_session::{
    models::{
        validated::time::ValidatedTimeDelta, TemplateScheduleValidationError,
        ValidatedTemplateTrainPath,
    },
    DraftTemplateSchedule, TemplateTrainPathOrSpaceTime,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ValidatedTemplateTrainPathOrSpaceTime {
    TrainPath(ValidatedTemplateTrainPath),
    SpaceTime(ValidatedTimeDelta),
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateSchedule {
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
        let name_exists = Validated::from(domain_rules::name_exists(draft.name().map(Into::into)));

        let start_time_exists =
            Validated::from(domain_rules::start_time_exists(draft.start_time()));

        let train_paths_are_valid = Validated::from(
            domain_rules::all_train_paths_exist_and_space_times_are_positive(
                draft.train_paths().cloned().collect(),
            )
            .and_then(domain_rules::non_empty_train_path)
            .and_then(domain_rules::schedule_duration_is_invalid),
        );

        Validated::map3(
            name_exists,
            start_time_exists,
            train_paths_are_valid,
            |name, start, (paths, duration)| Self {
                id: draft.schedule_id().unwrap_or(TemplateScheduleId::new_v4()),
                name,
                note: draft.note().map(|n| n.to_string()),
                start_time: start,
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

mod domain_rules {
    use super::*;

    pub(super) fn name_exists(
        name: Option<String>,
    ) -> Result<String, TemplateScheduleValidationError> {
        name.ok_or(TemplateScheduleValidationError::NotNamed)
    }
    pub(super) fn start_time_exists(
        start_time: Option<NaiveTime>,
    ) -> Result<NaiveTime, TemplateScheduleValidationError> {
        start_time.ok_or(TemplateScheduleValidationError::WithoutStartTime)
    }
    pub(super) fn all_train_paths_exist_and_space_times_are_positive(
        train_paths: Vec<TemplateTrainPathOrSpaceTime>,
    ) -> Result<Vec<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError> {
        let mut validated_train_paths = Vec::new();
        for p in train_paths {
            match p {
                TemplateTrainPathOrSpaceTime::TrainPath(p) => {
                    validated_train_paths.push(ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p));
                }
                TemplateTrainPathOrSpaceTime::SpaceTime(d) => {
                    let d = ValidatedTimeDelta::new(d)
                        .map_err(TemplateScheduleValidationError::SpaceTimeNotPositive)?;
                    validated_train_paths.push(ValidatedTemplateTrainPathOrSpaceTime::SpaceTime(d));
                }
                TemplateTrainPathOrSpaceTime::DeletedTrainPath(i) => {
                    return Err(TemplateScheduleValidationError::TrainPathNotFound {
                        train_path_id: i,
                    });
                }
            }
        }
        Ok(validated_train_paths)
    }
    pub(super) fn non_empty_train_path(
        train_paths: Vec<ValidatedTemplateTrainPathOrSpaceTime>,
    ) -> Result<NEVec<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError> {
        if !train_paths
            .iter()
            .any(|p| matches!(p, ValidatedTemplateTrainPathOrSpaceTime::TrainPath(_)))
        {
            return Err(TemplateScheduleValidationError::EmptySchedule);
        }
        let train_paths = NEVec::try_from_vec(train_paths)
            .ok_or(TemplateScheduleValidationError::EmptySchedule)?;
        Ok(train_paths)
    }

    pub(super) fn schedule_duration_is_invalid(
        train_paths: NEVec<ValidatedTemplateTrainPathOrSpaceTime>,
    ) -> Result<
        (
            NEVec<ValidatedTemplateTrainPathOrSpaceTime>,
            ValidatedTimeDelta,
        ),
        TemplateScheduleValidationError,
    > {
        let total_duration = train_paths
            .iter()
            .map(|p| match p {
                ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p) => p.duration().as_time_delta(),
                ValidatedTemplateTrainPathOrSpaceTime::SpaceTime(d) => d.as_time_delta(),
            })
            .sum::<TimeDelta>();

        let duration = ValidatedTimeDelta::new(total_duration)
            .map_err(TemplateScheduleValidationError::InvalidScheduleDuration)?;

        Ok((train_paths, duration))
    }
}

#[cfg(test)]
mod _test_schedule;
