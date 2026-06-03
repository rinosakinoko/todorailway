use thiserror::Error;

use crate::{dispatch_session::DispatchError, models::validated::ValidationError};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("dispatch session error")]
    Dispatch(#[source] DispatchError),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("Invariant violated")]
    InvariantViolated(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),
}

impl From<DispatchError> for CoreError {
    fn from(error: DispatchError) -> Self {
        match error {
            DispatchError::InvariantViolated(e) => CoreError::InvariantViolated(Box::new(e)),
            e => CoreError::Dispatch(e),
        }
    }
}
