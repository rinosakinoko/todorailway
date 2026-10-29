use todorailway_types::{TaskId, TimelineElementId};

use crate::models::{checked_mapping::CheckedTaskMapping, CoreRestoreError, TaskMapping, TaskView};

#[derive(Debug, Clone)]
pub(crate) struct Task {
    id: TaskId,
    title: String,
    note: Option<String>,
    element_id: Option<TimelineElementId>,
}

impl Task {
    pub(crate) fn id(&self) -> &TaskId {
        &self.id
    }
    pub(crate) fn title(&self) -> &str {
        &self.title
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn element_id(&self) -> Option<TimelineElementId> {
        self.element_id
    }
}
impl From<CheckedTaskMapping> for Task {
    fn from(checked_task: CheckedTaskMapping) -> Self {
        Self {
            id: checked_task.id,
            title: checked_task.title,
            note: checked_task.note,
            element_id: checked_task.element_id,
        }
    }
}
impl From<Task> for TaskMapping {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            note: task.note,
            element_id: task.element_id,
        }
    }
}

impl From<Task> for TaskView {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            note: task.note,
            element_id: task.element_id,
        }
    }
}
impl TryFrom<TaskMapping> for Task {
    type Error = CoreRestoreError;

    fn try_from(value: TaskMapping) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.id,
            title: value.title,
            note: value.note,
            element_id: value.element_id,
        })
    }
}
