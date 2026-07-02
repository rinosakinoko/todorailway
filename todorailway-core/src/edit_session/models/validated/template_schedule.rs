use chrono::{NaiveTime, TimeDelta};
use nonempty::NonEmpty;
use todorailway_types::TemplateScheduleId;

use crate::edit_session::{
    models::{
        validated::time::PositiveTimeDelta, TemplateScheduleValidationError,
        ValidatedTemplateTrainPath,
    },
    DraftTemplateSchedule, TemplateTrainPathOrSpaceTime,
};
use domain_rules::inspect_template_schedule_fields;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ValidatedTemplateTrainPathOrSpaceTime {
    TrainPath(ValidatedTemplateTrainPath),
    SpaceTime(PositiveTimeDelta),
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateSchedule {
    id: TemplateScheduleId,
    name: String,
    note: Option<String>,
    start_time: NaiveTime,
    train_paths: NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
    cached_duration: PositiveTimeDelta,
}

impl ValidatedTemplateSchedule {
    pub(crate) fn from_draft(
        draft: &DraftTemplateSchedule,
    ) -> Result<Self, TemplateScheduleValidationError> {
        let (name, start_time, train_paths, cached_duration) =
            match inspect_template_schedule_fields(draft) {
                Ok((name, start_time, train_paths, duration)) => {
                    (name, start_time, train_paths, duration)
                }
                Err(errs) => {
                    return Err(errs.head);
                }
            };

        Ok(Self {
            id: draft.schedule_id().unwrap_or(TemplateScheduleId::new_v4()),
            name,
            note: draft.note().map(|n| n.to_string()),
            start_time,
            train_paths,
            cached_duration,
        })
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
    let result = inspect_template_schedule_fields(draft);
    match result {
        Ok(_) => vec![],
        Err(errs) => errs.into_iter().map(Into::into).collect(),
    }
}

mod domain_rules {
    use super::*;
    pub(super) fn inspect_template_schedule_fields(
        draft: &DraftTemplateSchedule,
    ) -> Result<
        (
            String,
            NaiveTime,
            NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
            PositiveTimeDelta,
        ),
        NonEmpty<TemplateScheduleValidationError>,
    > {
        let (name, start_time, train_paths) = (
            draft.name().map(|n| n.to_string()),
            draft.start_time(),
            draft.train_paths().cloned().collect(),
        );

        let train_paths_are_valid = all_train_paths_exist_and_space_times_are_positive(train_paths)
            .and_then(non_empty_train_path)
            .and_then(schedule_duration_is_invalid);

        // あまりにも見づらくなったら、train_pathのも合わせてマクロで共通化してもいいかも。まあ無理にやろうとするのはやめとこ。
        match (
            name_exists(name),
            start_time_exists(start_time),
            train_paths_are_valid,
        ) {
            (Ok(name), Ok(start_time), Ok(paths_and_duration)) => {
                Ok((name, start_time, paths_and_duration.0, paths_and_duration.1))
            }
            (name_res, start_time_res, train_paths_res) => {
                let mut errs = Vec::new();
                if let Err(e) = name_res {
                    errs.push(e);
                }
                if let Err(e) = start_time_res {
                    errs.push(e);
                }
                if let Err(e) = train_paths_res {
                    errs.push(e);
                }

                let errs = NonEmpty::from_vec(errs).unwrap(); // ここは絶対に空にならないので unwrap してよい // ここが空になるのは、すべてがOkだった場合だけで、すでにその場合は上の match で Ok が返っているので、ここに来ることはない。
                Err(errs)
            }
        }
    }

    fn name_exists(name: Option<String>) -> Result<String, TemplateScheduleValidationError> {
        name.ok_or(TemplateScheduleValidationError::NotNamed)
    }
    fn start_time_exists(
        start_time: Option<NaiveTime>,
    ) -> Result<NaiveTime, TemplateScheduleValidationError> {
        start_time.ok_or(TemplateScheduleValidationError::WithoutStartTime)
    }
    fn all_train_paths_exist_and_space_times_are_positive(
        train_paths: Vec<TemplateTrainPathOrSpaceTime>,
    ) -> Result<Vec<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError> {
        let mut validated_train_paths = Vec::new();
        for p in train_paths {
            match p {
                TemplateTrainPathOrSpaceTime::TrainPath(p) => {
                    validated_train_paths.push(ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p));
                }
                TemplateTrainPathOrSpaceTime::SpaceTime(d) => {
                    let d = PositiveTimeDelta::new(d)
                        .map_err(|e| TemplateScheduleValidationError::SpaceTimeNotPositive(e))?;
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
    fn non_empty_train_path(
        train_paths: Vec<ValidatedTemplateTrainPathOrSpaceTime>,
    ) -> Result<NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError>
    {
        if !train_paths
            .iter()
            .any(|p| matches!(p, ValidatedTemplateTrainPathOrSpaceTime::TrainPath(_)))
        {
            return Err(TemplateScheduleValidationError::EmptySchedule);
        }
        let train_paths = NonEmpty::from_vec(train_paths)
            .ok_or(TemplateScheduleValidationError::EmptySchedule)?;
        Ok(train_paths)
    }

    fn schedule_duration_is_invalid(
        train_paths: NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
    ) -> Result<
        (
            NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
            PositiveTimeDelta,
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

        let duration = PositiveTimeDelta::new(total_duration)
            .map_err(|e| TemplateScheduleValidationError::InvalidScheduleDuration(e))?;

        Ok((train_paths, duration))
    }
}
