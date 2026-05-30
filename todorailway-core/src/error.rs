use thiserror::Error;

use crate::{dispatch_session::DispatchError, models::validated::ValidatedModelError};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CoreError {
    #[error(transparent)]
    ValidatedModelError(#[from] ValidatedModelError),

    #[error(transparent)]
    DispatchError(#[from] DispatchError),
}
