use chrono::TimeDelta;
use todorailway_types::TimelineElementId;

use crate::edit_session::{
    models::draft::schedule::mapping::DraftTimelineElementMapping, ValidatedTemplateTimelineElement,
};

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub(crate) struct DraftTimelineElement(DraftSegment, DraftBuffer);
impl DraftTimelineElement {
    pub(crate) fn restore(mapping: DraftTimelineElementMapping) -> Self {
        Self(
            DraftSegment {
                id: mapping.0.id,
                name: mapping.0.name,
                note: mapping.0.note,
                duration: mapping.0.duration,
            },
            DraftBuffer {
                id: mapping.1.id,
                name: mapping.1.name,
                duration: mapping.1.duration,
            },
        )
    }

    pub(crate) fn new_with_template(template: &ValidatedTemplateTimelineElement) -> Self {
        Self(
            DraftSegment {
                id: TimelineElementId::new_v4(),
                name: template.segment().name().to_string().into(),
                note: template.segment().note().map(Into::into),
                duration: template.segment().duration().as_time_delta(),
            },
            DraftBuffer {
                id: TimelineElementId::new_v4(),
                name: template.buffer().name().map(Into::into),
                duration: template.buffer().duration().as_time_delta(),
            },
        )
    }
    pub(crate) fn segment(&self) -> &DraftSegment {
        &self.0
    }
    pub(crate) fn segment_mut(&mut self) -> &mut DraftSegment {
        &mut self.0
    }
    pub(crate) fn buffer(&self) -> &DraftBuffer {
        &self.1
    }
    pub(crate) fn buffer_mut(&mut self) -> &mut DraftBuffer {
        &mut self.1
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DraftSegment {
    id: TimelineElementId,
    name: Option<String>,
    note: Option<String>,
    duration: TimeDelta,
}
impl Default for DraftSegment {
    fn default() -> Self {
        Self {
            id: TimelineElementId::new_v4(),
            name: None,
            note: None,
            duration: TimeDelta::minutes(25),
        }
    }
}
impl DraftSegment {
    pub(crate) fn id(&self) -> TimelineElementId {
        self.id
    }
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn duration(&self) -> TimeDelta {
        self.duration
    }
    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_duration(&mut self, duration: TimeDelta) {
        self.duration = duration;
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DraftBuffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: TimeDelta,
}
impl Default for DraftBuffer {
    fn default() -> Self {
        Self {
            id: TimelineElementId::new_v4(),
            name: None,
            duration: TimeDelta::minutes(5),
        }
    }
}
impl DraftBuffer {
    pub(crate) fn id(&self) -> TimelineElementId {
        self.id
    }
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn duration(&self) -> TimeDelta {
        self.duration
    }
    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_duration(&mut self, duration: TimeDelta) {
        self.duration = duration;
    }
}
