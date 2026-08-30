use chrono::TimeDelta;
use uuid::Uuid;

use crate::edit_session::{DraftTemplateTimelineElementMapping, DraftTemplateTimelineElementView};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateTimelineElement {
    id_key: Uuid,
    name: String,
    note: Option<String>,
    segment: TimeDelta,
    buffer: TimeDelta,
}

#[cfg(test)]
impl Default for DraftTemplateTimelineElement {
    fn default() -> Self {
        Self {
            id_key: Uuid::new_v4(),
            name: String::new(),
            note: None,
            segment: TimeDelta::minutes(25),
            buffer: TimeDelta::minutes(5),
        }
    }
}
impl DraftTemplateTimelineElement {
    pub(crate) fn new(name: String, segment: TimeDelta, buffer: TimeDelta) -> Self {
        Self {
            id_key: Uuid::new_v4(),
            name,
            note: None,
            segment,
            buffer,
        }
    }
    pub(crate) fn id_key(&self) -> Uuid {
        self.id_key
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn segment(&self) -> TimeDelta {
        self.segment
    }
    pub(crate) fn buffer(&self) -> TimeDelta {
        self.buffer
    }
    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_segment(&mut self, segment: TimeDelta) {
        self.segment = segment;
    }
    pub(crate) fn set_buffer(&mut self, buffer: TimeDelta) {
        self.buffer = buffer;
    }
}

impl From<&DraftTemplateTimelineElement> for DraftTemplateTimelineElementMapping {
    fn from(element: &DraftTemplateTimelineElement) -> Self {
        Self {
            name: element.name().to_string(),
            note: element.note().map(|n| n.to_string()),
            segment: element.segment(),
            buffer: element.buffer(),
        }
    }
}

impl From<&DraftTemplateTimelineElement> for DraftTemplateTimelineElementView {
    fn from(element: &DraftTemplateTimelineElement) -> Self {
        Self {
            id_key: element.id_key,
            name: element.name().to_string(),
            note: element.note().map(|n| n.to_string()),
            segment: element.segment(),
            buffer: element.buffer(),
        }
    }
}
impl From<DraftTemplateTimelineElementMapping> for DraftTemplateTimelineElement {
    fn from(value: DraftTemplateTimelineElementMapping) -> Self {
        Self {
            id_key: Uuid::new_v4(),
            name: value.name,
            note: value.note,
            segment: value.segment,
            buffer: value.buffer,
        }
    }
}
