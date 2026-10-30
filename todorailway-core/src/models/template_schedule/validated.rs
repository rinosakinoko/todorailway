mod template_schedule;

pub(crate) use template_schedule::{
    warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
    ValidatedTemplateTrainPathOrSpaceTime,
};

#[cfg(test)]
mod _test_template_schedule;
