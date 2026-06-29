mod error;
mod schedule;
mod train_path;

pub use error::TemplateValidationError;

pub use schedule::{
    DraftTemplateScheduleWarning, ValidatedTemplateSchedule, ValidatedTemplateTrainPathOrSpaceTime,
};
pub use train_path::{
    DraftTemplateTrainPathWarning, ValidatedTemplateBuffer, ValidatedTemplateSegment,
    ValidatedTemplateTimelineElement, ValidatedTemplateTrainPath,
};

pub(crate) use error::{TemplateScheduleValidationError, TemplateTrainPathValidationError};
pub(crate) use schedule::warnings_for_template_schedule;
pub(crate) use train_path::warnings_for_template_train_path;
