pub(crate) mod draft;
pub(crate) mod raw;
pub(crate) mod validated;

pub use raw::{RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath};

pub use validated::{
    ValidatedBuffer, ValidatedSchedule, ValidatedSegment, ValidatedTask, ValidatedTimeRange,
    ValidatedTimelineElement, ValidatedTrainPath,
};
