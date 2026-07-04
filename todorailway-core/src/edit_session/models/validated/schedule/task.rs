use todorailway_types::{TaskId, TimelineElementId};
use validated::Validated;

use crate::edit_session::{models::validated::error::TaskValidationError, DraftTask};

#[derive(Debug, Clone)]
pub(crate) struct ValidatedTask {
    id: TaskId,
    title: String,
    note: Option<String>,
    segment_id: Option<TimelineElementId>,
}
impl ValidatedTask {
    pub(crate) fn from_draft(draft: &DraftTask) -> Validated<Self, TaskValidationError> {
        let id = draft.id().cloned().unwrap_or_else(TaskId::new_v4);
        let title = Validated::from(domain_rules::title_exists(draft.title().map(Into::into)));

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

mod domain_rules {
    use crate::edit_session::models::validated::error::TaskValidationError;

    pub(super) fn title_exists(title: Option<String>) -> Result<String, TaskValidationError> {
        title.ok_or(TaskValidationError::NotTitled)
    }
}
