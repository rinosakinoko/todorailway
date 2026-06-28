use chrono::{Duration, NaiveTime};
use nonempty::NonEmpty;
use todorailway_types::TemplateScheduleId;

use crate::{
    edit_session::{DraftTemplateSchedule, TemplateTrainPathOrSpaceTime},
    models::{TemplateScheduleValidationError, ValidatedTemplateTrainPath},
};
use inspection::inspect_template_schedule_fields;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ValidatedTemplateTrainPathOrSpaceTime {
    TrainPath(ValidatedTemplateTrainPath),
    SpaceTime(Duration),
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateSchedule {
    id: TemplateScheduleId,
    name: String,
    note: Option<String>,
    start_time: NaiveTime,
    train_paths: NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
}

impl ValidatedTemplateSchedule {
    pub(crate) fn from_draft(
        draft: &DraftTemplateSchedule,
    ) -> Result<Self, TemplateScheduleValidationError> {
        let (name, start_time, train_paths) = match inspect_template_schedule_fields(draft) {
            Ok((name, start_time, train_paths)) => (name, start_time, train_paths),
            Err(errs) => {
                return Err(errs.head);
            }
        };

        Ok(Self {
            id: draft.schedule_id().unwrap_or(TemplateScheduleId::new_v4()),
            name,
            note: draft.note().cloned(),
            start_time,
            train_paths,
        })
    }
}

pub enum DraftTemplateScheduleWarning {
    NotNamed,
    EmptySchedule,
    DeletedTrainPath,
    TooLongSchedule,
    WithoutStartTime,
}
impl From<TemplateScheduleValidationError> for DraftTemplateScheduleWarning {
    fn from(err: TemplateScheduleValidationError) -> Self {
        match err {
            TemplateScheduleValidationError::NotNamed => Self::NotNamed,
            TemplateScheduleValidationError::EmptySchedule => Self::EmptySchedule,
            TemplateScheduleValidationError::TrainPathNotFound { .. } => Self::DeletedTrainPath,
            TemplateScheduleValidationError::TooLongSchedule => Self::TooLongSchedule,
            TemplateScheduleValidationError::WithoutStartTime => Self::WithoutStartTime,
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

mod inspection {
    use super::*;
    pub(crate) fn inspect_template_schedule_fields(
        draft: &DraftTemplateSchedule,
    ) -> Result<
        (
            String,
            NaiveTime,
            NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
        ),
        NonEmpty<TemplateScheduleValidationError>,
    > {
        let (name, start_time, train_paths) = (
            draft.name().cloned(),
            draft.start_time(),
            draft.train_paths().cloned().collect(),
        );

        let name_res = should_have_name(name);
        let start_time_res = should_have_start_time(start_time);
        let train_paths_res = all_train_paths_should_be_valid(train_paths)
            .and_then(should_have_at_least_one_train_path)
            .and_then(schedule_should_have_duration_less_than_or_equal_to_24_hours);

        // あまりにも見づらくなったら、train_pathのも合わせてマクロで共通化してもいいかも。まあ無理にやろうとするのはやめとこ。
        match (name_res, start_time_res, train_paths_res) {
            (Ok(name), Ok(start_time), Ok(train_paths)) => Ok((name, start_time, train_paths)),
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

    fn should_have_name(name: Option<String>) -> Result<String, TemplateScheduleValidationError> {
        name.ok_or(TemplateScheduleValidationError::NotNamed)
    }
    fn should_have_start_time(
        start_time: Option<NaiveTime>,
    ) -> Result<NaiveTime, TemplateScheduleValidationError> {
        start_time.ok_or(TemplateScheduleValidationError::WithoutStartTime)
    }
    fn all_train_paths_should_be_valid(
        train_paths: Vec<TemplateTrainPathOrSpaceTime>,
    ) -> Result<Vec<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError> {
        let mut validated_train_paths = Vec::new();
        for p in train_paths {
            match p {
                TemplateTrainPathOrSpaceTime::TrainPath(p) => {
                    validated_train_paths.push(ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p));
                }
                TemplateTrainPathOrSpaceTime::SpaceTime(d) => {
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
    fn should_have_at_least_one_train_path(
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

    fn schedule_should_have_duration_less_than_or_equal_to_24_hours(
        train_paths: NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>,
    ) -> Result<NonEmpty<ValidatedTemplateTrainPathOrSpaceTime>, TemplateScheduleValidationError>
    {
        let total_duration = train_paths
            .iter()
            .map(|p| match p {
                ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p) => p.duration(),
                ValidatedTemplateTrainPathOrSpaceTime::SpaceTime(d) => *d,
            })
            .sum::<Duration>();
        if total_duration > Duration::hours(24) {
            return Err(TemplateScheduleValidationError::TooLongSchedule);
        }
        Ok(train_paths)
    }
}
