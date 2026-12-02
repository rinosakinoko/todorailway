mod schedule;
mod task;
mod time;
mod timeline_element;
mod train_path;

pub use schedule::DraftScheduleWarning;
pub(crate) use schedule::{warnings_for_schedule, ValidatedSchedule};

pub use task::DraftTaskWarning;
pub(crate) use task::ValidatedTask;

pub(crate) use time::ValidatedTimeDelta;

pub use timeline_element::DraftTimelineElementWarning;
pub(crate) use timeline_element::ValidatedTimelineElement;

pub use train_path::DraftTrainPathWarning;
pub(crate) use train_path::ValidatedTrainPath;

#[cfg(test)]
mod _test_schedule;
#[cfg(test)]
mod _test_task;
#[cfg(test)]
mod _test_timeline_element;
#[cfg(test)]
mod _test_train_path;
