use todorailway_types::{TaskId, TimelineElementId};

use crate::edit_session::models::draft::schedule::mapping::DraftTaskMapping;

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTask {
    id: TaskId,
    title: Option<String>,
    note: Option<String>,
    element_id: Option<TimelineElementId>,
}
impl Default for DraftTask {
    fn default() -> Self {
        Self {
            id: TaskId::new_v4(),
            title: None,
            note: None,
            element_id: None,
        }
    }
}
impl DraftTask {
    pub(crate) fn restore(mapping: DraftTaskMapping) -> Self {
        Self {
            id: mapping.id,
            title: mapping.title,
            note: mapping.note,
            element_id: mapping.element_id,
        }
    }
    pub(crate) fn id(&self) -> TaskId {
        self.id
    }
    pub(crate) fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn element_id(&self) -> Option<&TimelineElementId> {
        self.element_id.as_ref()
    }
    pub(crate) fn set_title(&mut self, title: String) {
        self.title = Some(title);
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_element_id(&mut self, element_id: Option<TimelineElementId>) {
        self.element_id = element_id;
    }
}
