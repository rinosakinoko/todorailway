mod error;
mod rules;
mod schedule;
mod template_schedule;
mod template_train_path;
mod time;

pub(crate) use error::{FromMEReult, IntoMEReult, MEResult};
pub use error::{
    MultipleErrors, ScheduleValidationError, TaskValidationError, TemplateScheduleValidationError,
    TemplateTimelineElementValidationError, TemplateTrainPathValidationError,
    TimelineElementValidationError, TrainPathValidationError, ValidatedTimeDeltaError,
    ValidationError,
};

pub(crate) use schedule::ValidatedSchedule;
pub use schedule::{
    DraftScheduleWarning, DraftTaskWarning, DraftTimelineElementWarning, DraftTrainPathWarning,
};
pub use template_schedule::DraftTemplateScheduleWarning;
pub(crate) use template_schedule::{
    ValidatedTemplateSchedule, ValidatedTemplateTrainPathOrSpaceTime,
};
pub use template_train_path::{DraftTemplateTimelineElementWarning, DraftTemplateTrainPathWarning};
pub(crate) use template_train_path::{
    ValidatedTemplateBuffer, ValidatedTemplateSegment, ValidatedTemplateTimelineElement,
    ValidatedTemplateTrainPath,
};

pub(crate) use schedule::warnings_for_schedule;
pub(crate) use template_schedule::warnings_for_template_schedule;
pub(crate) use template_train_path::warnings_for_template_train_path;
pub(crate) use time::ValidatedTimeDelta;
