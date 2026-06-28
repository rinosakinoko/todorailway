use chrono::{Duration, NaiveTime};
use nonempty::NonEmpty;
use todorailway_types::TemplateScheduleId;

use crate::{
    edit_session::{DraftTemplateSchedule, TemplateTrainPathOrSpaceTime},
    models::{TemplateScheduleValidationError, ValidatedTemplateTrainPath},
};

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
        let id = draft.schedule_id().unwrap_or(TemplateScheduleId::new_v4());
        let name = draft
            .name()
            .ok_or(TemplateScheduleValidationError::NotNamed)?
            .clone();
        let start_time = draft
            .start_time()
            .ok_or(TemplateScheduleValidationError::WithoutStartTime)?;

        let train_paths = draft
            .train_paths()
            .map(|p| match p {
                TemplateTrainPathOrSpaceTime::TrainPath(p) => {
                    Ok(ValidatedTemplateTrainPathOrSpaceTime::TrainPath(p.clone()))
                }
                TemplateTrainPathOrSpaceTime::SpaceTime(d) => {
                    Ok(ValidatedTemplateTrainPathOrSpaceTime::SpaceTime(*d))
                }
                TemplateTrainPathOrSpaceTime::DeletedTrainPath(i) => {
                    Err(TemplateScheduleValidationError::TrainPathNotFound { train_path_id: *i })
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !train_paths
            .iter()
            .any(|p| matches!(p, ValidatedTemplateTrainPathOrSpaceTime::TrainPath(_)))
        {
            return Err(TemplateScheduleValidationError::EmptySchedule);
        };
        let train_paths = NonEmpty::from_vec(train_paths)
            .ok_or(TemplateScheduleValidationError::EmptySchedule)?;

        let is_duration_less_than_or_equal_to_24_hours = draft
            .train_paths()
            .filter_map(|p| match p {
                TemplateTrainPathOrSpaceTime::TrainPath(p) => Some(p.duration()),
                TemplateTrainPathOrSpaceTime::SpaceTime(d) => Some(*d),
                TemplateTrainPathOrSpaceTime::DeletedTrainPath(_) => None,
            })
            .sum::<Duration>()
            <= Duration::hours(24);
        if !is_duration_less_than_or_equal_to_24_hours {
            return Err(TemplateScheduleValidationError::TooLongSchedule);
        };

        Ok(Self {
            id,
            name,
            note: draft.note().cloned(),
            start_time,
            train_paths,
        })
    }
}
