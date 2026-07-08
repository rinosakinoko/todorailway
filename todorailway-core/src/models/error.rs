use thiserror::Error;

use crate::edit_session::CoreEditError;

#[derive(Debug, Error, PartialEq, Eq)]

pub(crate) enum RestoreError {
    #[error("the train path has no timeline elements")]
    EmptyTrainPaths,

    #[error("the schedule has no train paths")]
    EmptySchedule,

    #[error("TimeDelta is NOT positive")]
    NotPositiveTimeDelta,
}

impl From<RestoreError> for CoreEditError {
    fn from(value: RestoreError) -> Self {
        CoreEditError::Restore(Box::new(value))
    }
}
