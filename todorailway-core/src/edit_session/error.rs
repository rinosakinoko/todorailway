use thiserror::Error;

#[derive(Debug, Error)]
pub enum EditError {
    #[error(
        "Invalid index for timeline elements: index {index} is out of bounds for length {length}"
    )]
    InvalidIndex { length: usize, index: usize },

    #[error("Invalid command for the current draft type")]
    InvalidDraftType,
}
