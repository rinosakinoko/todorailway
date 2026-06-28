mod error;
mod schedule;
mod train_path;

pub use error::TemplateValidationError;

pub use schedule::{
    DraftTemplateScheduleWarning, ValidatedTemplateSchedule, ValidatedTemplateTrainPathOrSpaceTime,
};
pub use train_path::ValidatedTemplateTrainPath;

pub(crate) use error::{TemplateScheduleValidationError, TemplateTrainPathValidationError};
pub(crate) use schedule::warnings_for_template_schedule;
