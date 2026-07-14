mod schedule;
mod template_schedule;
mod template_train_path;
use chrono::{DateTime, NaiveDate, Utc};
pub use schedule::*;
pub use template_schedule::*;
pub use template_train_path::*;
use todorailway_types::DraftId;

use crate::edit_session::{
    AvailableCommands, CoreEditError, ScheduleEditContext, TemplateScheduleRestoreMap,
    TrainPathEditContext,
};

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

    pub(crate) fn available_commands(&self) -> AvailableCommands {
        match self {
            Draft::Schedule(draft) => {
                let context = ScheduleEditContext {
                    train_paths_count: draft.train_paths_len(),
                    space_time_idxs: draft.space_time_idxs().collect(),
                };
                let train_paths = draft
                    .train_paths()
                    .enumerate()
                    .filter_map(|(i, p)| match p {
                        DraftTrainPathOrSpaceTime::TrainPath(p) => Some(TrainPathEditContext {
                            timeline_elements_count: p.timeline_elements_len(),
                            train_path_index: i,
                        }),
                        _ => None,
                    })
                    .collect();
                AvailableCommands::Schedule {
                    context,
                    train_paths,
                    tasks_count: draft.tasks_len(),
                }
            }
            Draft::TemplateSchedule(draft) => {
                let context = ScheduleEditContext {
                    train_paths_count: draft.train_paths_len(),
                    space_time_idxs: draft.space_time_idxs().collect(),
                };
                AvailableCommands::TemplateSchedule { context }
            }
            Draft::TemplateTrainPath(draft) => AvailableCommands::TemplateTrainPath {
                timeline_elements_count: draft.timeline_elements_len(),
            },
        }
    }
}
