use thiserror::Error;

use crate::{
    dispatch_session::DispatchError,
    edit_session::EditError,
    models::{validated::ValidationError, TemplateValidationError},
};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("dispatch session error")]
    Dispatch(#[source] DispatchError),

    #[error("edit session error")]
    Edit(#[source] EditError),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error(transparent)]
    TemplateValidation(#[from] TemplateValidationError),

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

impl From<EditError> for CoreError {
    fn from(error: EditError) -> Self {
        CoreError::Edit(error)
    }
}
