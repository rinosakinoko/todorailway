use chrono::TimeDelta;

use crate::edit_session::{
    DraftTemplateBufferMapping, DraftTemplateBufferView, DraftTemplateSegmentMapping,
    DraftTemplateSegmentView, DraftTemplateTimelineElementMapping,
    DraftTemplateTimelineElementView,
};

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub(crate) struct DraftTemplateTimelineElement(DraftTemplateSegment, DraftTemplateBuffer);
impl DraftTemplateTimelineElement {
    pub(crate) fn segment(&self) -> &DraftTemplateSegment {
        &self.0
    }
    pub(crate) fn segment_mut(&mut self) -> &mut DraftTemplateSegment {
        &mut self.0
    }
    pub(crate) fn buffer(&self) -> &DraftTemplateBuffer {
        &self.1
    }
    pub(crate) fn buffer_mut(&mut self) -> &mut DraftTemplateBuffer {
        &mut self.1
    }
}

impl From<&DraftTemplateTimelineElement> for DraftTemplateTimelineElementMapping {
    fn from(element: &DraftTemplateTimelineElement) -> Self {
        Self(element.segment().into(), element.buffer().into())
    }
}

impl From<&DraftTemplateTimelineElement> for DraftTemplateTimelineElementView {
    fn from(element: &DraftTemplateTimelineElement) -> Self {
        Self(element.segment().into(), element.buffer().into())
    }
}
impl From<DraftTemplateTimelineElementMapping> for DraftTemplateTimelineElement {
    fn from(value: DraftTemplateTimelineElementMapping) -> Self {
        Self(value.0.into(), value.1.into())
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateSegment {
    name: Option<String>,
    note: Option<String>,
    duration: TimeDelta,
}
impl DraftTemplateSegment {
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
impl Default for DraftTemplateSegment {
    fn default() -> Self {
        Self {
            name: None,
            note: None,
            duration: TimeDelta::minutes(25),
        }
    }
}

impl From<&DraftTemplateSegment> for DraftTemplateSegmentMapping {
    fn from(segment: &DraftTemplateSegment) -> Self {
        Self {
            name: segment.name.clone(),
            note: segment.note.clone(),
            duration: segment.duration,
        }
    }
}
impl From<&DraftTemplateSegment> for DraftTemplateSegmentView {
    fn from(segment: &DraftTemplateSegment) -> Self {
        Self {
            name: segment.name().map(|n| n.to_string()),
            note: segment.note().map(|n| n.to_string()),
            duration: segment.duration(),
        }
    }
}
impl From<DraftTemplateSegmentMapping> for DraftTemplateSegment {
    fn from(value: DraftTemplateSegmentMapping) -> Self {
        Self {
            name: value.name,
            note: value.note,
            duration: value.duration,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateBuffer {
    name: Option<String>,
    duration: TimeDelta,
}
impl DraftTemplateBuffer {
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
impl Default for DraftTemplateBuffer {
    fn default() -> Self {
        Self {
            name: None,
            duration: TimeDelta::minutes(5),
        }
    }
}

impl From<&DraftTemplateBuffer> for DraftTemplateBufferMapping {
    fn from(buffer: &DraftTemplateBuffer) -> Self {
        Self {
            name: buffer.name.clone(),
            duration: buffer.duration,
        }
    }
}
impl From<&DraftTemplateBuffer> for DraftTemplateBufferView {
    fn from(buffer: &DraftTemplateBuffer) -> Self {
        Self {
            name: buffer.name().map(|n| n.to_string()),
            duration: buffer.duration(),
        }
    }
}

impl From<DraftTemplateBufferMapping> for DraftTemplateBuffer {
    fn from(value: DraftTemplateBufferMapping) -> Self {
        Self {
            name: value.name,
            duration: value.duration,
        }
    }
}
