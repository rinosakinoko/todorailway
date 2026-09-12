mod checked_mapping;
mod domain;
mod error;
mod persist_map;
mod restore_map;
pub(crate) use checked_mapping::{
    CheckedTemplateScheduleMapping, CheckedTemplateTimelineElementMapping,
    CheckedTemplateTrainPathMapping, CheckedTemplateTrainPathOrSpaceTimeMapping,
};
pub(crate) use domain::{
    TemplateSchedule, TemplateTimelineElement, TemplateTrainPath, TemplateTrainPathOrSpaceTime,
};

pub use restore_map::{
    TemplateScheduleRestoreMap, TemplateTimelineElementRestoreMap,
    TemplateTrainPathOrSpaceTimeRestoreMap, TemplateTrainPathRestoreMap,
};

pub use persist_map::{
    TemplateSchedulePersistMap, TemplateTimelineElementPersistMap,
    TemplateTrainPathOrSpaceTimePersistMap, TemplateTrainPathPersistMap,
};

pub(crate) use error::TemplateRestoreError;
