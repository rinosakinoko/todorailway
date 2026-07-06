use thiserror::Error;
use todorailway_types::TemplateTrainPathId;

#[derive(Debug, Error, PartialEq, Eq)]

pub enum ValidationError {
    #[error(transparent)]
    Schedule(#[from] ScheduleValidationError),

    #[error(transparent)]
    TemplateSchedule(#[from] TemplateScheduleValidationError),

    #[error(transparent)]
    TemplateTrainPath(#[from] TemplateTrainPathValidationError),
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

    #[error("an error occurred while validating a timeline element")]
    TimelineElement {
        index: usize,
        #[source]
        source: TimelineElementValidationError,
    },

    #[error(transparent)]
    InvalidTotalDuration(#[from] ValidatedTimeDeltaError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TimelineElementValidationError {
    #[error("Timeline element should have a segment name.")]
    NotNamedSegment,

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
    SpaceTimeNotPositive(#[source] ValidatedTimeDeltaError),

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

    #[error("an error occurred while validating a timeline element")]
    TimelineElement {
        index: usize,
        #[source]
        source: TemplateTimelineElementValidationError,
    },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TemplateTimelineElementValidationError {
    #[error("Timeline element should have a segment name.")]
    NotNamedSegment,

    #[error("Segment duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidSegmentDuration(#[source] ValidatedTimeDeltaError),

    #[error("Buffer duration should be more than 0 and less than or equal to 24 hours.")]
    InvalidBufferDuration(#[source] ValidatedTimeDeltaError),
}
