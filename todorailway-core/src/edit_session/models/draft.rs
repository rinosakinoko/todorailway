mod schedule;
mod template_schedule;
mod template_train_path;
pub use schedule::*;
pub use template_schedule::*;
pub use template_train_path::*;

use crate::edit_session::models::{draft::schedule::DraftSchedule, ValidatedTemplateTrainPath};

#[derive(Debug)]
pub(crate) enum Draft {
    Schedule(DraftSchedule),
    TemplateSchedule(DraftTemplateSchedule),
    TemplateTrainPath(DraftTemplateTrainPath),
}
impl Draft {
    pub(crate) fn new_schedule() -> Self {
        Self::Schedule(DraftSchedule::default())
    }
    pub(crate) fn new_template_schedule() -> Self {
        Self::TemplateSchedule(DraftTemplateSchedule::default())
    }

    pub(crate) fn new_template_train_path() -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::default())
    }

    pub(crate) fn from_template_schedule_mapping(
        mapping: DraftTemplateScheduleRestoreMap,
        train_paths: Vec<ValidatedTemplateTrainPath>,
    ) -> Self {
        Self::TemplateSchedule(DraftTemplateSchedule::restore(mapping, train_paths))
    }

    pub(crate) fn from_template_train_path_mapping(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::restore(mapping))
    }
}
