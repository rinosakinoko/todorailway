use thiserror::Error;

use crate::edit_session::ValidationError;

#[derive(Debug, Error)]
pub enum CoreEditError {
    #[error(transparent)]
    InvalidOperation(#[from] InvalidOperationError),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("Restore failed. Broken data detected.")]
    Restore(#[source] Box<dyn std::error::Error + Send + Sync>),
}
#[derive(Debug, Error)]
pub enum InvalidOperationError {
    #[error(
        "Invalid index for timeline elements: index {index} is out of bounds for length {length}"
    )]
    InvalidIndexForTimelineElements { length: usize, index: usize },

    #[error("Invalid index for train paths: index {index} is out of bounds for length {length}")]
    InvalidIndexForTrainPaths { length: usize, index: usize },

    #[error("Invalid index for tasks: index {index} is out of bounds for length {length}")]
    InvalidIndexForTasks { length: usize, index: usize },

    #[error("This command is not supported for Time Space.")]
    AttemptToEditTimeSpaceWithCommandForTrainPath,

    #[error("This command is not supported for Train Path.")]
    AttemptToEditTrainPathWithCommandForTimeSpace,

    #[error("Invalid command for the current draft type")]
    NotSupportedCommandForThisDraftType,
}
