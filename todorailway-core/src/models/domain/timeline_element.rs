use todorailway_types::TimelineElementId;

use crate::models::{
    checked_mapping::{CheckedBufferMapping, CheckedSegmentMapping, CheckedTimelineElementMapping},
    domain::time::PositiveTimeDelta,
    BufferMapping, RestoreError, SegmentMapping, TimelineElementMapping,
};

#[derive(Debug, Clone)]
pub(crate) struct TimelineElement(Segment, Buffer);

impl TimelineElement {
    pub(crate) fn segment(&self) -> &Segment {
        &self.0
    }
    pub(crate) fn buffer(&self) -> &Buffer {
        &self.1
    }
}
impl From<CheckedTimelineElementMapping> for TimelineElement {
    fn from(checked_timeline_element: CheckedTimelineElementMapping) -> Self {
        Self(
            checked_timeline_element.0.into(),
            checked_timeline_element.1.into(),
        )
    }
}
impl From<TimelineElement> for TimelineElementMapping {
    fn from(timeline_element: TimelineElement) -> Self {
        Self(timeline_element.0.into(), timeline_element.1.into())
    }
}

impl TryFrom<TimelineElementMapping> for TimelineElement {
    type Error = RestoreError;

    fn try_from(value: TimelineElementMapping) -> Result<Self, Self::Error> {
        let segment = value.0.try_into()?;
        let buffer = value.1.try_into()?;
        Ok(Self(segment, buffer))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Segment {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    duration: PositiveTimeDelta,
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
impl From<Segment> for SegmentMapping {
    fn from(segment: Segment) -> Self {
        Self {
            id: segment.id,
            name: segment.name,
            note: segment.note,
            duration: segment.duration.as_time_delta(),
        }
    }
}

impl TryFrom<SegmentMapping> for Segment {
    type Error = RestoreError;

    fn try_from(value: SegmentMapping) -> Result<Self, Self::Error> {
        let duration =
            PositiveTimeDelta::new(value.duration).ok_or(RestoreError::NotPositiveTimeDelta)?;

        Ok(Self {
            id: value.id,
            name: value.name,
            note: value.note,
            duration,
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Buffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: PositiveTimeDelta,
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

impl From<CheckedBufferMapping> for Buffer {
    fn from(checked_buffer: CheckedBufferMapping) -> Self {
        Self {
            id: checked_buffer.id,
            name: checked_buffer.name,
            duration: checked_buffer.duration,
        }
    }
}
impl From<Buffer> for BufferMapping {
    fn from(buffer: Buffer) -> Self {
        Self {
            id: buffer.id,
            name: buffer.name,
            duration: buffer.duration.as_time_delta(),
        }
    }
}

impl TryFrom<BufferMapping> for Buffer {
    type Error = RestoreError;

    fn try_from(value: BufferMapping) -> Result<Self, Self::Error> {
        let duration =
            PositiveTimeDelta::new(value.duration).ok_or(RestoreError::NotPositiveTimeDelta)?;

        Ok(Self {
            id: value.id,
            name: value.name,
            duration,
        })
    }
}
