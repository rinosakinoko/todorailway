use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{dispatch_session::DispatchError, models::validated::ValidatedModelError};

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoreError {
    #[error(transparent)]
    ValidatedModelError(#[from] ValidatedModelError),

    #[error(transparent)]
    DispatchError(#[from] DispatchError),
}
