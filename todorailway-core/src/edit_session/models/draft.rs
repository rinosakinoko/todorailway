mod helper;
mod schedule;
mod template_schedule;
mod template_train_path;
use chrono::{DateTime, NaiveDate, Utc};
use helper::*;
pub use schedule::*;
pub use template_schedule::*;
pub use template_train_path::*;
use todorailway_types::DraftId;

use crate::edit_session::{CoreEditError, TemplateScheduleRestoreMap};

#[derive(Debug)]
pub(crate) enum Draft {
    Schedule(DraftSchedule),
    TemplateSchedule(DraftTemplateSchedule),
    TemplateTrainPath(DraftTemplateTrainPath),
}
impl Draft {
    pub(crate) fn new_schedule(start_time: DateTime<Utc>) -> Self {
        Self::Schedule(DraftSchedule::new(start_time))
    }
    pub(crate) fn new_schedule_from_template(
        template: TemplateScheduleRestoreMap,
        date: NaiveDate,
    ) -> Result<Self, CoreEditError> {
        Ok(Self::Schedule(DraftSchedule::new_with_template(
            &template.try_into()?,
            date,
        )))
    }
    pub(crate) fn from_schedule_mapping(mapping: DraftScheduleMapping) -> Self {
        Self::Schedule(DraftSchedule::restore(mapping))
    }

    pub(crate) fn new_template_schedule() -> Self {
        Self::TemplateSchedule(DraftTemplateSchedule::default())
    }
    pub(crate) fn new_template_train_path() -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::default())
    }

    pub(crate) fn from_template_schedule_mapping(
        mapping: DraftTemplateScheduleRestoreMap,
    ) -> Result<Self, CoreEditError> {
        Ok(Self::TemplateSchedule(DraftTemplateSchedule::restore(
            mapping,
        )?))
    }
    pub(crate) fn from_template_train_path_mapping(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::restore(mapping))
    }

    pub(crate) fn draft_id(&self) -> DraftId {
        match self {
            Draft::Schedule(draft) => draft.draft_id(),
            Draft::TemplateSchedule(draft) => draft.draft_id(),
            Draft::TemplateTrainPath(draft) => draft.draft_id(),
        }
    }
}
