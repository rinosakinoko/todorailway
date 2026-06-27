use chrono::{DateTime, Utc};
use thiserror::Error;
use todorailway_types::{DraftId, DraftVersionId};

#[derive(Debug, Error)]

pub enum TemplateValidationError {
    #[error(transparent)]
    ScheduleValidation(#[from] TemplateScheduleValidationError),

    #[error(transparent)]
    TrainPathValidation(#[from] TemplateTrainPathValidationError),
}

#[derive(Debug, Error)]
pub enum TemplateScheduleValidationError {
    #[error("Schedule should have a name.")]
    NotNamed,

    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("Schedule should have a total duration less than or equal to 24 hours.")]
    TooLongSchedule {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        draft_id: DraftId,
        draft_version: DraftVersionId,
    },

    #[error("Validation error in one of the train_paths.")]
    TrainPathValidation {
        #[source]
        source: TemplateTrainPathValidationError,
        draft_id: DraftId,
        draft_version: DraftVersionId,
    },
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
