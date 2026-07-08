mod checked_mapping;
mod domain;
mod error;
mod persist_map;
mod restore_map;
pub(crate) use checked_mapping::{
    CheckedTemplateBufferMapping, CheckedTemplateScheduleMapping, CheckedTemplateSegmentMapping,
    CheckedTemplateTimelineElementMapping, CheckedTemplateTrainPathMapping,
    CheckedTemplateTrainPathOrSpaceTimeMapping,
};
pub(crate) use domain::{
    TemplateBuffer, TemplateSchedule, TemplateSegment, TemplateTimelineElement, TemplateTrainPath,
    TemplateTrainPathOrSpaceTime,
};

pub use restore_map::{
    TemplateBufferRestoreMap, TemplateScheduleRestoreMap, TemplateSegmentRestoreMap,
    TemplateTimelineElementRestoreMap, TemplateTrainPathOrSpaceTimeRestoreMap,
    TemplateTrainPathRestoreMap,
};

pub use persist_map::{
    TemplateBufferPersistMap, TemplateSchedulePersistMap, TemplateSegmentPersistMap,
    TemplateTimelineElementPersistMap, TemplateTrainPathOrSpaceTimePersistMap,
    TemplateTrainPathPersistMap,
};

pub(crate) use error::TemplateRestoreError;
