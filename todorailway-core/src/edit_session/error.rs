use thiserror::Error;

#[derive(Debug, Error)]
pub enum EditError {
    #[error("Invalid index for timeline elements")]
    InvalidIndex,
}
