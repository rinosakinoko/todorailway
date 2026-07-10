use chrono::TimeDelta;

use crate::edit_session::{DraftTemplateTimelineElementMapping, DraftTemplateTimelineElementView};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateTimelineElement {
    name: Option<String>,
    note: Option<String>,
    segment: TimeDelta,
    buffer: TimeDelta,
}
impl Default for DraftTemplateTimelineElement {
    fn default() -> Self {
        Self {
            name: None,
            note: None,
            segment: TimeDelta::minutes(25),
            buffer: TimeDelta::minutes(5),
        }
    }
}
impl DraftTemplateTimelineElement {
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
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
        self.name = Some(name);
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
            name: element.name().map(|n| n.to_string()),
            note: element.note().map(|n| n.to_string()),
            segment: element.segment(),
            buffer: element.buffer(),
        }
    }
}

impl From<&DraftTemplateTimelineElement> for DraftTemplateTimelineElementView {
    fn from(element: &DraftTemplateTimelineElement) -> Self {
        Self {
            name: element.name().map(|n| n.to_string()),
            note: element.note().map(|n| n.to_string()),
            segment: element.segment(),
            buffer: element.buffer(),
        }
    }
}
impl From<DraftTemplateTimelineElementMapping> for DraftTemplateTimelineElement {
    fn from(value: DraftTemplateTimelineElementMapping) -> Self {
        Self {
            name: value.name,
            note: value.note,
            segment: value.segment,
            buffer: value.buffer,
        }
    }
}
