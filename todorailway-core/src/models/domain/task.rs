use todorailway_types::{TaskId, TimelineElementId};

use crate::models::{checked_mapping::CheckedTaskMapping, RestoreError, TaskMapping};

#[derive(Debug, Clone)]
pub(crate) struct Task {
    id: TaskId,
    title: String,
    note: Option<String>,
    segment_id: Option<TimelineElementId>,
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
    pub(crate) fn segment_id(&self) -> Option<TimelineElementId> {
        self.segment_id
    }
}
impl From<CheckedTaskMapping> for Task {
    fn from(checked_task: CheckedTaskMapping) -> Self {
        Self {
            id: checked_task.id,
            title: checked_task.title,
            note: checked_task.note,
            segment_id: checked_task.segment_id,
        }
    }
}
impl From<Task> for TaskMapping {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            note: task.note,
            segment_id: task.segment_id,
        }
    }
}

impl TryFrom<TaskMapping> for Task {
    type Error = RestoreError;

    fn try_from(value: TaskMapping) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.id,
            title: value.title,
            note: value.note,
            segment_id: value.segment_id,
        })
    }
}
