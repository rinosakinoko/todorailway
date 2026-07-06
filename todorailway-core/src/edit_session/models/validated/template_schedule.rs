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
        let name_and_start_time_exist = {
            let name = Validated::from(domain_rules::name_exists(draft.name().map(Into::into)));

            let start_time = Validated::from(domain_rules::start_time_exists(draft.start_time()));

            Validated::map2(name, start_time, |name, start_time| (name, start_time))
        };
        let validated_train_paths_and_duration = {
            let train_paths = domain_rules::parse_train_paths(draft.train_paths());

            let duration = Validated::from(domain_rules::schedule_duration_is_invalid(
                draft.train_paths(),
            ));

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

    use crate::edit_session::models::validated::utils::transpose_validated_nevec;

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
    pub(super) fn parse_train_paths<'a>(
        train_paths: impl Iterator<Item = &'a TemplateTrainPathOrSpaceTime>,
    ) -> Validated<NEVec<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError>
    {
        let mut validateds = Vec::new();
        for p in train_paths {
            validateds.push(Validated::from(validate_train_path(p.clone())));
        }

        let nevec_paths = match NEVec::try_from_vec(validateds)
            .ok_or(TemplateScheduleValidationError::EmptySchedule)
        {
            Ok(nevec) => nevec,
            Err(e) => return Validated::from(Err(e)),
        };

        transpose_validated_nevec(nevec_paths)
    }

    fn validate_train_path(
        path: TemplateTrainPathOrSpaceTime,
    ) -> Result<ValidatedTemplateTrainPathOrSpaceTime, TemplateScheduleValidationError> {
        match path {
            TemplateTrainPathOrSpaceTime::TrainPath(p) => {
                Ok(ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p))
            }
            TemplateTrainPathOrSpaceTime::SpaceTime(d) => {
                let d = ValidatedTimeDelta::new(d)
                    .map_err(TemplateScheduleValidationError::SpaceTimeNotPositive)?;
                Ok(ValidatedTemplateTrainPathOrSpaceTime::SpaceTime(d))
            }
            TemplateTrainPathOrSpaceTime::DeletedTrainPath(i) => {
                Err(TemplateScheduleValidationError::TrainPathNotFound { train_path_id: i })
            }
        }
    }

    pub(super) fn schedule_duration_is_invalid<'a>(
        train_paths: impl Iterator<Item = &'a TemplateTrainPathOrSpaceTime>,
    ) -> Result<ValidatedTimeDelta, TemplateScheduleValidationError> {
        let total_duration = train_paths
            .map(|p| match p {
                TemplateTrainPathOrSpaceTime::TrainPath(p) => p.duration().as_time_delta(),
                TemplateTrainPathOrSpaceTime::SpaceTime(d) => *d,
                TemplateTrainPathOrSpaceTime::DeletedTrainPath(_) => TimeDelta::zero(),
            })
            .sum::<TimeDelta>();

        ValidatedTimeDelta::new(total_duration)
            .map_err(TemplateScheduleValidationError::InvalidScheduleDuration)
    }
}

#[cfg(test)]
mod _test_schedule;
