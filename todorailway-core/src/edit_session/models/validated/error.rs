use chrono::{DateTime, Utc};
use thiserror::Error;
use todorailway_types::{DraftId, DraftVersionId, TemplateTrainPathId};

#[derive(Debug, Error)]

pub enum ValidationError {
    #[error(transparent)]
    TemplateScheduleValidation(#[from] TemplateScheduleValidationError),

    #[error(transparent)]
    TemplateTrainPathValidation(#[from] TemplateTrainPathValidationError),
}

#[derive(Debug, Error)]
pub enum TemplateScheduleValidationError {
    #[error("Schedule should have a name.")]
    NotNamed,

    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("Schedule should have a start_time.")]
    WithoutStartTime,

    #[error("Train path with id {train_path_id} not found in schedule.")]
    TrainPathNotFound { train_path_id: TemplateTrainPathId },

    #[error("Schedule should have a total duration less than or equal to 24 hours.")]
    TooLongSchedule,
}

#[derive(Debug, Error)]
pub enum TemplateTrainPathValidationError {
    #[error("TrainPath should have a name.")]
    NotNamed,

    #[error("TrainPath should have a train_type.")]
    WithoutTrainType,

    #[error("TrainPath has no timeline elements.")]
    EmptyTrainPath,

    #[error("Timeline element should have a segment name.")]
    NotNamedSegment { index: usize },

    #[error("TrainPath should have a total duration less than or equal to 24 hours.")]
    TooLongTrainPath,
}
