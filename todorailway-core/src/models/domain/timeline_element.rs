use todorailway_types::TimelineElementId;

use crate::models::{
    checked_mapping::{CheckedBufferMapping, CheckedSegmentMapping, CheckedTimelineElementMapping},
    domain::time::PositiveTimeDelta,
};

#[derive(Debug, Clone)]
pub(crate) struct TimelineElement(Segment, Buffer);
impl From<CheckedTimelineElementMapping> for TimelineElement {
    fn from(checked_timeline_element: CheckedTimelineElementMapping) -> Self {
        Self(
            checked_timeline_element.0.into(),
            checked_timeline_element.1.into(),
        )
    }
}
impl TimelineElement {
    pub(crate) fn segment(&self) -> &Segment {
        &self.0
    }
    pub(crate) fn buffer(&self) -> &Buffer {
        &self.1
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Segment {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    duration: PositiveTimeDelta,
}
impl From<CheckedSegmentMapping> for Segment {
    fn from(checked_segment: CheckedSegmentMapping) -> Self {
        Self {
            id: checked_segment.id,
            name: checked_segment.name,
            note: checked_segment.note,
            duration: checked_segment.duration,
        }
    }
}

impl Segment {
    pub(crate) fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Buffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: PositiveTimeDelta,
}
impl From<CheckedBufferMapping> for Buffer {
    fn from(checked_buffer: CheckedBufferMapping) -> Self {
        Self {
            id: checked_buffer.id,
            name: checked_buffer.name,
            duration: checked_buffer.duration,
        }
    }
}

impl Buffer {
    pub(crate) fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}
