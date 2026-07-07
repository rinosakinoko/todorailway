mod error;
mod rules;
mod schedule;
mod template_schedule;
mod template_train_path;
mod time;

pub use error::{
    ScheduleValidationError, TaskValidationError, TemplateScheduleValidationError,
    TemplateTimelineElementValidationError, TemplateTrainPathValidationError,
    TimelineElementValidationError, TrainPathValidationError, ValidatedTimeDeltaError,
    ValidationError,
};

pub use schedule::{DraftScheduleWarning, ValidatedSchedule};

pub use template_schedule::{
    DraftTemplateScheduleWarning, ValidatedTemplateSchedule, ValidatedTemplateTrainPathOrSpaceTime,
};
pub use template_train_path::{
    DraftTemplateTrainPathWarning, ValidatedTemplateBuffer, ValidatedTemplateSegment,
    ValidatedTemplateTimelineElement, ValidatedTemplateTrainPath,
};

pub(crate) use template_schedule::warnings_for_template_schedule;
pub(crate) use template_train_path::warnings_for_template_train_path;

pub(crate) use time::ValidatedTimeDelta;
