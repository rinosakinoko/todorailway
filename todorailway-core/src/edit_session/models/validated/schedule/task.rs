use todorailway_types::{TaskId, TimelineElementId};
use validated::Validated;

use crate::{
    edit_session::{models::validated::error::TaskValidationError, DraftTask},
    models::{checked_mapping::CheckedTaskMapping, Task},
};

#[derive(Debug, Clone)]
pub struct ValidatedTask {
    id: TaskId,
    title: String,
    note: Option<String>,
    element_id: Option<TimelineElementId>,
}
impl ValidatedTask {
    pub(crate) fn from_draft(draft: &DraftTask) -> Validated<Self, TaskValidationError> {
        let id = draft.id();
        let title = draft.title().to_string();

        Validated::Good(ValidatedTask {
            id,
            title,
            note: draft.note().map(Into::into),
            element_id: draft.element_id().cloned(),
        })
    }
}

impl From<ValidatedTask> for CheckedTaskMapping {
    fn from(value: ValidatedTask) -> Self {
        Self {
            id: value.id,
            title: value.title,
            note: value.note,
            element_id: value.element_id,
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
