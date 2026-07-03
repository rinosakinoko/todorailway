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

    #[error("TimeDelta should be less than or equal to 24 hours.")]
    TooLong,

    #[error("PositiveTimeDelta addition overflowed.")]
    AdditionOverflow,
}

#[derive(Debug, Error)]
pub enum ScheduleValidationError {
    #[error("Schedule should have a name.")]
    NotNamed,

    #[error("Schedule should have a start_time.")]
    WithoutStartTime,

    #[error("Schedule has no train_paths.")]
    EmptySchedule,

    #[error("SpaceTime duration should be positive.")]
    SpaceTimeNotPositive(#[source] PositiveTimeDeltaError),

    #[error("an error occurred while validating a train path")]
    TrainPath {
        index: usize,
        #[source]
        source: TrainPathValidationError,
    },

    #[error("an error occurred while validating a task")]
    Task {
        index: usize,
        #[source]
        source: TaskValidationError,
    },
}

#[derive(Debug, Error)]
pub enum TaskValidationError {
    #[error("Task should have a title.")]
    NotTitled,
}

#[derive(Debug, Error)]
pub enum TrainPathValidationError {
    #[error("TrainPath should have a name.")]
    NotNamed,

    #[error("TrainPath should have a train_type.")]
    WithoutTrainType,

    #[error("TrainPath has no timeline elements.")]
    EmptyTrainPath,

    #[error("an error occurred while validating a timeline element")]
    TimelineElement {
        index: usize,
        #[source]
        source: TimelineElementValidationError,
    },

    #[error(transparent)]
    InvalidTotalDuration(#[from] PositiveTimeDeltaError),
}

#[derive(Debug, Error)]
pub enum TimelineElementValidationError {
    #[error("Timeline element should have a segment name.")]
    NotNamedSegment,

    #[error("Segment duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidSegmentDuration(#[source] PositiveTimeDeltaError),

    #[error("Buffer duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidBufferDuration(#[source] PositiveTimeDeltaError),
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
