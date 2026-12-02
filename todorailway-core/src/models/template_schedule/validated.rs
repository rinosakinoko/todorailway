mod template_schedule;

pub use template_schedule::DraftTemplateScheduleWarning;
pub(crate) use template_schedule::{
    warnings_for_template_schedule, ValidatedTemplateSchedule,
    ValidatedTemplateTrainPathOrSpaceTime,
};

#[cfg(test)]
mod _test_template_schedule;
