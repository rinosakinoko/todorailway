use thiserror::Error;

use crate::edit_session::CoreEditError;

#[derive(Debug, Error, PartialEq, Eq)]

pub enum CoreRestoreError {
    #[error("the train path has no timeline elements")]
    EmptyTrainPath,

    #[error("the schedule has no train paths")]
    EmptySchedule,

    #[error("a task has invalid element id: {details}")]
    InvalidElementIdInTask { details: String },

    #[error("TimeDelta is NOT positive: {details}")]
    NotPositiveTimeDelta { details: String },
}

impl From<CoreRestoreError> for CoreEditError {
    fn from(value: CoreRestoreError) -> Self {
        CoreEditError::Restore(Box::new(value))
    }
}
