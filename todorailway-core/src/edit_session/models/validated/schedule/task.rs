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
    element_id: Option<TimelineElementId>,
}
impl ValidatedTask {
    pub(crate) fn from_draft(
        draft: &DraftTask,
        valid_elem_ids: &[TimelineElementId],
    ) -> Validated<Self, TaskValidationError> {
        let id = draft.id();
        let title = draft.title().to_string();

        let element_id = Validated::from(rules::element_id_is_valid(
            draft.element_id().copied(),
            valid_elem_ids,
        ));

        Validated::map(element_id, |element_id| Self {
            id,
            title,
            note: draft.note().map(Into::into),
            element_id,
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
    HasInvalidElementId,
}

impl From<TaskValidationError> for DraftTaskWarning {
    fn from(err: TaskValidationError) -> Self {
        match err {
            TaskValidationError::HasInvalidElementId { .. } => Self::HasInvalidElementId,
        }
    }
}
