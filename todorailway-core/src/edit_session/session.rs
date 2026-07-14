use serde::{Deserialize, Serialize};
use uuid::Uuid;
mod impl_edit_schedule;
mod impl_edit_temp_path;
mod impl_edit_temp_schedule;

use crate::edit_session::{
    commands::{
        EditCommandForTemplateTimelineElement, EditCommandForTemplateTrainPath,
        EditSessionInitOption,
    },
    models::Draft,
    CoreEditError, DraftScheduleMapping, DraftTemplateTrainPath,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct EditSessionId(Uuid);
impl EditSessionId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug)]
pub struct CoreEditSession {
    session_id: EditSessionId,
    draft: Draft,
}
// 編集ロジックは、Draftの型ごとに分けて子モジュール内に実装しています
impl CoreEditSession {
    pub fn new(option: EditSessionInitOption) -> Result<Self, CoreEditError> {
        let draft = match option {
            EditSessionInitOption::NewTemplateSchedule => Draft::new_template_schedule(),
            EditSessionInitOption::RestoreTemplateSchedule(mapping) => {
                Draft::from_template_schedule_mapping(mapping)?
            }

            EditSessionInitOption::NewTemplateTrainPath => Draft::new_template_train_path(),
            EditSessionInitOption::RestoreTemplateTrainPath(mapping) => {
                Draft::from_template_train_path_mapping(mapping)
            }

            EditSessionInitOption::NewSchedule(start_time) => Draft::new_schedule(start_time),
            EditSessionInitOption::NewScheduleFromTemplate(template, date) => {
                Draft::new_schedule_from_template(template, date)?
            }
            EditSessionInitOption::RestoreSchedule(mapping) => {
                Draft::from_schedule_mapping(mapping)
            }
            EditSessionInitOption::ReEditSchedule(schedule) => Draft::from_schedule_mapping(
                DraftScheduleMapping::from_domain_with_version_incremention(schedule),
            ),
        };
        Ok(Self {
            session_id: EditSessionId::new_v4(),
            draft,
        })
    }

    pub fn session_id(&self) -> &EditSessionId {
        &self.session_id
    }
}
