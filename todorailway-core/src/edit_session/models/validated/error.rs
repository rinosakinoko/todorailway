use thiserror::Error;
use todorailway_types::TemplateTrainPathId;

#[derive(Debug, Error)]

pub enum ValidationError {
    #[error(transparent)]
    Schedule(#[from] ScheduleValidationError),

    #[error(transparent)]
    TemplateSchedule(#[from] TemplateScheduleValidationError),

    #[error(transparent)]
    TemplateTrainPath(#[from] TemplateTrainPathValidationError),
}

#[derive(Debug, Error)]
pub enum PositiveTimeDeltaError {
    #[error("TimeDelta should be positive.")]
    NotPositive,

    #[error("PositiveTimeDelta addition overflowed.")]
    AdditionOverflow,

    #[error("TimeDelta should be less than or equal to 24 hours.")]
    TooLongTimeDelta,
}

#[derive(Debug, Error)]
pub enum ScheduleValidationError {
    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("an error occurred while validating a train path")]
    TrainPath {
        index: usize,
        #[source]
        source: TrainPathValidationError,
    },
}

#[derive(Debug, Error)]
pub enum TrainPathValidationError {
    #[error("TrainPath has no segments.")]
    EmptyTrainPath,
}

#[derive(Debug, Error)]
pub enum TemplateScheduleValidationError {
    #[error("Schedule should have a name.")]
    NotNamed,

    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("Schedule should have a start_time.")]
    WithoutStartTime,

    #[error("Train path with id {train_path_id} not found in schedule.")]
    TrainPathNotFound { train_path_id: TemplateTrainPathId },

    #[error("SpaceTime duration should be positive.")]
    SpaceTimeNotPositive(#[source] PositiveTimeDeltaError),

    #[error("Schedule should have a total duration less than or equal to 24 hours.")]
    InvalidScheduleDuration(#[source] PositiveTimeDeltaError),
}

#[derive(Debug, Error)]
pub enum TemplateTrainPathValidationError {
    #[error("TrainPath should have a name.")]
    NotNamed,

    #[error("TrainPath should have a train_type.")]
    WithoutTrainType,

    #[error("TrainPath has no timeline elements.")]
    EmptyTrainPath,

    #[error("Timeline element should have a segment name.")]
    NotNamedSegment { index: usize },

    #[error("Timeline duration should be positive.")]
    TimelineElementDurationNotPositive(#[source] PositiveTimeDeltaError),

    #[error("TrainPath should have a total duration less than or equal to 24 hours.")]
    InvalidTotalDuration(#[source] PositiveTimeDeltaError),
}
