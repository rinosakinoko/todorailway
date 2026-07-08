use todorailway_types::{TaskId, TimelineElementId};
use validated::Validated;

use super::super::rules::task::domain as rules;
use crate::{
    edit_session::{models::validated::error::TaskValidationError, DraftTask},
    models::{checked_mapping::CheckedTaskMapping, Task},
};

#[derive(Debug, Clone)]
pub struct ValidatedTask {
    id: TaskId,
    title: String,
    note: Option<String>,
    segment_id: Option<TimelineElementId>,
}
impl ValidatedTask {
    pub(crate) fn from_draft(draft: &DraftTask) -> Validated<Self, TaskValidationError> {
        let id = draft.id();
        let title = Validated::from(rules::title_exists(draft.title().map(Into::into)));

        title.map(|t| ValidatedTask {
            id,
            title: t,
            note: draft.note().map(Into::into),
            segment_id: draft.segment_id().cloned(),
        })
    }

    pub(crate) fn id(&self) -> &TaskId {
        &self.id
    }
    pub(crate) fn title(&self) -> &str {
        &self.title
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn segment_id(&self) -> Option<&TimelineElementId> {
        self.segment_id.as_ref()
    }
}

impl From<ValidatedTask> for CheckedTaskMapping {
    fn from(value: ValidatedTask) -> Self {
        Self {
            id: value.id,
            title: value.title,
            note: value.note,
            segment_id: value.segment_id,
        }
    }
}

impl From<ValidatedTask> for Task {
    fn from(value: ValidatedTask) -> Self {
        let map = CheckedTaskMapping::from(value);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTaskWarning {
    NotTitled,
}

impl From<TaskValidationError> for DraftTaskWarning {
    fn from(err: TaskValidationError) -> Self {
        match err {
            TaskValidationError::NotTitled => Self::NotTitled,
        }
    }
}
