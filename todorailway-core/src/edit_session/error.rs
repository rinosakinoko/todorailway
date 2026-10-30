use thiserror::Error;
use todorailway_types::{TaskId, TemplateTrainPathId, TimelineElementId, TrainPathId};
use uuid::Uuid;

use crate::models::{CoreModelError, ValidationError};

#[derive(Debug, Error)]
pub enum CoreEditError {
    #[error(transparent)]
    InvalidOperation(#[from] InvalidOperationError),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("Restore failed. Broken data detected.")]
    Restore(#[source] Box<dyn std::error::Error + Send + Sync>),

    #[error("Model error")]
    Model(#[from] CoreModelError),
}

#[derive(Debug, Error)]
pub enum InvalidOperationError {
    #[error("Timeline element not found: id {id}")]
    TimelineElementIdNotFound { id: TimelineElementId },

    #[error("Template timeline element not found: id {id_key}")]
    TemplateTimelineElementIdNotFound { id_key: Uuid },

    #[error("Train path not found: id {id}")]
    TrainPathIdNotFound { id: TrainPathId },

    #[error("Task not found: id {id}")]
    TaskIdNotFound { id: TaskId },

    #[error("This command is not supported for Time Space.")]
    AttemptToEditTimeSpaceWithCommandForTrainPath,

    #[error("This command is not supported for Train Path.")]
    AttemptToEditTrainPathWithCommandForTimeSpace,

    #[error("Invalid command for the current draft type")]
    NotSupportedCommandForThisDraftType,
}
