use thiserror::Error;

use crate::edit_session::ValidationError;

#[derive(Debug, Error)]
pub enum EditError {
    #[error(
        "Invalid index for timeline elements: index {index} is out of bounds for length {length}"
    )]
    InvalidIndexForTimelineElements { length: usize, index: usize },

    #[error("Invalid index for train paths: index {index} is out of bounds for length {length}")]
    InvalidIndexForTrainPaths { length: usize, index: usize },

    #[error("Invalid index for tasks: index {index} is out of bounds for length {length}")]
    InvalidIndexForTasks { length: usize, index: usize },

    #[error("Invalid command for the current draft type")]
    InvalidDraftType,

    #[error(transparent)]
    Validation(#[from] ValidationError),
}
