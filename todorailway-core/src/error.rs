use thiserror::Error;

use crate::{
    dispatch_session::CoreDispatchError, edit_session::CoreEditError,
    models::validated::ValidationError as OldValidationError,
};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("dispatch session error")]
    Dispatch(#[source] CoreDispatchError),

    #[error("edit session error")]
    Edit(#[source] CoreEditError),

    #[error(transparent)]
    OldValidation(#[from] OldValidationError),

    #[error("Invariant violated")]
    InvariantViolated(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),
}

impl From<CoreDispatchError> for CoreError {
    fn from(error: CoreDispatchError) -> Self {
        match error {
            CoreDispatchError::InvariantViolated(e) => CoreError::InvariantViolated(Box::new(e)),
            e => CoreError::Dispatch(e),
        }
    }
}

impl From<CoreEditError> for CoreError {
    fn from(error: CoreEditError) -> Self {
        CoreError::Edit(error)
    }
}
