use thiserror::Error;
use todorailway_types::{TaskId, TemplateTrainPathId, TimelineElementId, TrainPathId};
use uuid::Uuid;

use crate::models::ValidationError;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreModelError {
    #[error("restore failed")]
    Restore(#[from] Box<RestoreError>),

    #[error("draft mutation failed")]
    DraftMutation(#[from] Box<DraftMutationError>),

    #[error("validation failed")]
    Validation(#[from] Box<ValidationError>),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum RestoreError {
    #[error("the train path has no timeline elements")]
    EmptyTrainPath,

    #[error("the schedule has no train paths")]
    EmptySchedule,

    #[error("a task has invalid element id: {details}")]
    InvalidElementIdInTask { details: String },

    #[error("TimeDelta is NOT positive: {details}")]
    NotPositiveTimeDelta { details: String },
    #[error("the train path has been deleted, but it is still referenced in the schedule: {id}")]
    DeletedTrainPath { id: TemplateTrainPathId },
}

impl From<RestoreError> for CoreModelError {
    fn from(value: RestoreError) -> Self {
        CoreModelError::Restore(Box::new(value))
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum DraftMutationError {
    #[error(
        "Invalid index for timeline elements: index {index} is out of bounds for length {length}"
    )]
    InvalidIndexForTimelineElements { length: usize, index: usize },

    #[error("Timeline element not found: id {id}")]
    TimelineElementIdNotFound { id: TimelineElementId },

    #[error("Template timeline element not found: id {id_key}")]
    TemplateTimelineElementIdNotFound { id_key: Uuid },

    #[error("Invalid index for train paths: index {index} is out of bounds for length {length}")]
    InvalidIndexForTrainPaths { length: usize, index: usize },

    #[error("Train path not found: id {id}")]
    TrainPathIdNotFound { id: TrainPathId },

    #[error("Template train path not found: id {id}")]
    TemplateTrainPathIdNotFound { id: TemplateTrainPathId },

    #[error("Space time not found: id {id_key}")]
    SpaceTimeIdNotFound { id_key: Uuid },

    #[error("Task not found: id {id}")]
    TaskIdNotFound { id: TaskId },

    #[error("Invalid index for tasks: index {index} is out of bounds for length {length}")]
    InvalidIndexForTasks { length: usize, index: usize },
}

impl From<DraftMutationError> for CoreModelError {
    fn from(value: DraftMutationError) -> Self {
        CoreModelError::DraftMutation(Box::new(value))
    }
}
