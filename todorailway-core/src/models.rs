pub(crate) mod id;
pub(crate) mod raw;
pub(crate) mod validated;

pub use id::{ScheduleId, ScheduleKey, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId};

pub use raw::{RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath};

pub use validated::{
    ValidatedBuffer, ValidatedSchedule, ValidatedSegment, ValidatedTask, ValidatedTimeRange,
    ValidatedTimelineElement, ValidatedTrainPath,
};
