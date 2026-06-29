use todorailway_types::{DraftId, DraftVersionId, ScheduleId, ScheduleVersionId};

use crate::{
    edit_session::models::ValidatedTemplateTrainPath,
    edit_session::{DraftTemplateScheduleMapping, DraftTemplateTrainPath},
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftSchedule {
    schedule_key: Option<(ScheduleId, ScheduleVersionId)>,
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    note: Option<String>,
    is_archived: Option<bool>,
    train_paths: Vec<DraftTrainPath>,
    tasks: Vec<DraftTask>,
}
impl Default for DraftSchedule {
    fn default() -> Self {
        Self {
            schedule_key: None,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            note: None,
            is_archived: None,
            train_paths: Vec::new(),
            tasks: Vec::new(),
        }
    }
}

impl DraftSchedule {
    fn from_template_schedule_mapping(
        mapping: DraftTemplateScheduleMapping,
        train_paths: Vec<ValidatedTemplateTrainPath>,
    ) -> Self {
        Self {
            schedule_key: None,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            note: mapping.note,
            is_archived: None,
            train_paths: unimplemented!(),
            tasks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTrainPath {}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTask {}
