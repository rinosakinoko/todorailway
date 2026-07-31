use std::{fmt::Display, ops::Deref};

use nonempty_collections::NEVec;
use thiserror::Error;
use todorailway_types::TemplateTrainPathId;
use validated::Validated;

#[derive(Debug, Error, PartialEq, Eq)]

pub enum ValidationError {
    #[error("Failed to validate a schedule")]
    Schedule {
        #[source]
        source: MultipleErrors<ScheduleValidationError>,
    },

    #[error("Failed to validate a template schedule")]
    TemplateSchedule {
        #[source]
        source: MultipleErrors<TemplateScheduleValidationError>,
    },

    #[error("Failed to validate a template train path")]
    TemplateTrainPath {
        #[source]
        source: MultipleErrors<TemplateTrainPathValidationError>,
    },
}
impl From<MultipleErrors<ScheduleValidationError>> for ValidationError {
    fn from(errors: MultipleErrors<ScheduleValidationError>) -> Self {
        Self::Schedule { source: errors }
    }
}
impl From<MultipleErrors<TemplateScheduleValidationError>> for ValidationError {
    fn from(errors: MultipleErrors<TemplateScheduleValidationError>) -> Self {
        Self::TemplateSchedule { source: errors }
    }
}
impl From<MultipleErrors<TemplateTrainPathValidationError>> for ValidationError {
    fn from(errors: MultipleErrors<TemplateTrainPathValidationError>) -> Self {
        Self::TemplateTrainPath { source: errors }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidatedTimeDeltaError {
    #[error("TimeDelta should be positive.")]
    NotPositive,

    #[error("TimeDelta should be less than or equal to 24 hours.")]
    TooLong,

    #[error("ValidatedTimeDelta addition overflowed.")]
    AdditionOverflow,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScheduleValidationError {
    #[error("Schedule should have a name.")]
    NotNamed,

    #[error("Schedule should have a start_time.")]
    WithoutStartTime,

    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("SpaceTime duration should be positive.")]
    SpaceTimeNotPositive {
        index: usize,
        #[source]
        source: ValidatedTimeDeltaError,
    },

    #[error("some errors occurred while validating a train path")]
    TrainPath {
        index: usize,
        #[source]
        source: MultipleErrors<TrainPathValidationError>,
    },

    #[error("some errors occurred while validating a task")]
    Task {
        index: usize,
        #[source]
        source: MultipleErrors<TaskValidationError>,
    },
    #[error("Task has a invalid segment id.")]
    TaskHasInvalidSegmentId { index: usize },

    #[error("Schedule should have a total duration less than or equal to 24 hours.")]
    InvalidScheduleDuration(#[source] ValidatedTimeDeltaError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TaskValidationError {
    #[error("Task should have a title.")]
    NotTitled,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TrainPathValidationError {
    #[error("TrainPath should have a name.")]
    NotNamed,

    #[error("TrainPath should have a train_type.")]
    WithoutTrainType,

    #[error("TrainPath has no timeline elements.")]
    EmptyTrainPath,

    #[error("some errors occurred while validating a timeline element")]
    TimelineElement {
        index: usize,
        #[source]
        source: MultipleErrors<TimelineElementValidationError>,
    },

    #[error(transparent)]
    InvalidTotalDuration(#[from] ValidatedTimeDeltaError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TimelineElementValidationError {
    #[error("Timeline element should have a  name.")]
    NotNamed,

    #[error("Segment duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidSegmentDuration(#[source] ValidatedTimeDeltaError),

    #[error("Buffer duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidBufferDuration(#[source] ValidatedTimeDeltaError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TemplateScheduleValidationError {
    #[error("Schedule should have a name.")]
    NotNamed,

    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("Schedule should have a start_time.")]
    WithoutStartTime,

    #[error("Train path with id {train_path_id} not found in schedule.")]
    TrainPathNotFound {
        index: usize,
        train_path_id: TemplateTrainPathId,
    },

    #[error("SpaceTime duration should be positive.")]
    SpaceTimeNotPositive {
        index: usize,
        #[source]
        source: ValidatedTimeDeltaError,
    },

    #[error("Schedule should have a total duration less than or equal to 24 hours.")]
    InvalidScheduleDuration(#[source] ValidatedTimeDeltaError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TemplateTrainPathValidationError {
    #[error("TrainPath should have a name.")]
    NotNamed,

    #[error("TrainPath should have a train_type.")]
    WithoutTrainType,

    #[error("TrainPath has no timeline elements.")]
    EmptyTrainPath,

    #[error("TrainPath should have a total duration less than or equal to 24 hours.")]
    InvalidTotalDuration(#[source] ValidatedTimeDeltaError),

    #[error("some errors occurred while validating a timeline element")]
    TimelineElement {
        index: usize,
        #[source]
        source: MultipleErrors<TemplateTimelineElementValidationError>,
    },
}
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TemplateTimelineElementValidationError {
    #[error("Timeline element should have a  name.")]
    NotNamed,

    #[error("Segment duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidSegmentDuration(#[source] ValidatedTimeDeltaError),

    #[error("Buffer duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidBufferDuration(#[source] ValidatedTimeDeltaError),
}

// ===============
// Error Utilities
// ===============

pub(crate) type MEResult<T, E> = Result<T, MultipleErrors<E>>;
pub(crate) trait FromMEReult<T, E> {
    fn from_meresult(value: MEResult<T, E>) -> Self;
}
impl<T, E> FromMEReult<T, E> for Validated<T, E> {
    fn from_meresult(value: MEResult<T, E>) -> Self {
        match value {
            Ok(v) => Validated::Good(v),
            Err(errs) => Validated::Fail(errs.0),
        }
    }
}
pub(crate) trait IntoMEReult<T, E> {
    fn into_meresult(self) -> MEResult<T, E>;
}
impl<T, E> IntoMEReult<T, E> for Validated<T, E> {
    fn into_meresult(self) -> MEResult<T, E> {
        match self {
            Validated::Good(v) => Ok(v),
            Validated::Fail(errs) => Err(errs.into()),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct MultipleErrors<T>(NEVec<T>);
impl<T> MultipleErrors<T> {
    pub fn into_nevec(self) -> NEVec<T> {
        self.0
    }
}
impl<T> From<NEVec<T>> for MultipleErrors<T> {
    fn from(errors: NEVec<T>) -> Self {
        Self(errors)
    }
}
impl<T> Deref for MultipleErrors<T> {
    type Target = NEVec<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<T: Display> Display for MultipleErrors<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, error) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, "; ")?; // エラー間の区切り
            }
            write!(f, "{}", error)?;
        }
        Ok(())
    }
}
impl<T: std::error::Error + 'static> std::error::Error for MultipleErrors<T> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // 最初の1つのエラーを source として返す
        Some(self.0.first())
    }
}
