mod mapping;
mod schedule;
mod task;
mod timeline_element;
mod train_path;
mod view;

pub use mapping::{
    DraftScheduleMapping, DraftTaskMapping, DraftTimelineElementMapping, DraftTrainPathMapping,
    DraftTrainPathOrSpaceTimeMapping,
};

pub(crate) use schedule::DraftSchedule;
pub(crate) use task::DraftTask;
pub(crate) use timeline_element::DraftTimelineElement;
pub(crate) use train_path::{DraftTrainPath, DraftTrainPathOrSpaceTime};
pub use view::{
    DraftScheduleView, DraftTaskView, DraftTimelineElementView, DraftTrainPathOrSpaceTimeView,
    DraftTrainPathView,
};

#[cfg(test)]
mod _test_schedule;

#[cfg(test)]
mod _test_train_path;
