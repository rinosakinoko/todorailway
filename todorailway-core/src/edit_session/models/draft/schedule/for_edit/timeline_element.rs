use chrono::TimeDelta;
use todorailway_types::TimelineElementId;

use crate::edit_session::{
    models::draft::schedule::mapping::DraftTimelineElementMapping, TemplateTimelineElement,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTimelineElement {
    id: TimelineElementId,
    name: Option<String>,
    note: Option<String>,
    segment: TimeDelta,
    buffer: TimeDelta,
}
impl DraftTimelineElement {
    pub(crate) fn restore(mapping: DraftTimelineElementMapping) -> Self {
        Self {
            id: mapping.id,
            name: mapping.name,
            note: mapping.note,
            segment: mapping.segment,
            buffer: mapping.buffer,
        }
    }

    pub(crate) fn new_with_template(template: &TemplateTimelineElement) -> Self {
        Self {
            id: TimelineElementId::new_v4(),
            name: template.name().to_string().into(),
            note: template.note().map(Into::into),
            segment: template.segment().as_time_delta(),
            buffer: template.buffer().as_time_delta(),
        }
    }

    pub(crate) fn id(&self) -> TimelineElementId {
        self.id
    }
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
    pub(crate) fn total_duration(&self) -> TimeDelta {
        self.segment + self.buffer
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
impl Default for DraftTimelineElement {
    fn default() -> Self {
        Self {
            id: TimelineElementId::new_v4(),
            name: None,
            note: None,
            segment: TimeDelta::minutes(25),
            buffer: TimeDelta::minutes(5),
        }
    }
}
