mod mapping;
mod template;
mod warning;

pub(crate) use template::{DraftTemplateSchedule, TemplateTrainPathOrSpaceTime};
pub(crate) use warning::warnings_for_template_schedule;

pub use mapping::{DraftTemplateScheduleMapping, TemplateTrainPathOrSpaceTimeMapping};
pub use warning::DraftTemplateScheduleWarning;
