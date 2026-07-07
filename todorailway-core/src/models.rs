pub(crate) mod checked_mapping;
pub(crate) mod domain;
pub(crate) mod raw;
pub(crate) mod validated;
pub use raw::{RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath};

pub(crate) use domain::*;
pub use validated::*;
