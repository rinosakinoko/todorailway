use todorailway_types::TimelineElementId;

use crate::models::{
    checked_mapping::CheckedTimelineElementMapping, domain::time::PositiveTimeDelta,
    CoreRestoreError, TimelineElementMapping, TimelineElementView,
};

#[derive(Debug, Clone)]
pub(crate) struct TimelineElement {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    segment: PositiveTimeDelta,
    buffer: PositiveTimeDelta,
}

impl TimelineElement {
    pub fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn segment(&self) -> PositiveTimeDelta {
        self.segment
    }
    pub fn buffer(&self) -> PositiveTimeDelta {
        self.buffer
    }
}
impl From<CheckedTimelineElementMapping> for TimelineElement {
    fn from(checked_timeline_element: CheckedTimelineElementMapping) -> Self {
        Self {
            id: checked_timeline_element.id,
            name: checked_timeline_element.name,
            note: checked_timeline_element.note,
            segment: checked_timeline_element.segment,
            buffer: checked_timeline_element.buffer,
        }
    }
}
impl From<TimelineElement> for TimelineElementMapping {
    fn from(timeline_element: TimelineElement) -> Self {
        Self {
            id: timeline_element.id,
            name: timeline_element.name,
            note: timeline_element.note,
            segment: timeline_element.segment.as_time_delta(),
            buffer: timeline_element.buffer.as_time_delta(),
        }
    }
}

impl From<TimelineElement> for TimelineElementView {
    fn from(timeline_element: TimelineElement) -> Self {
        Self {
            id: timeline_element.id,
            name: timeline_element.name,
            note: timeline_element.note,
            segment: timeline_element.segment.as_time_delta(),
            buffer: timeline_element.buffer.as_time_delta(),
        }
    }
}
impl TryFrom<TimelineElementMapping> for TimelineElement {
    type Error = CoreRestoreError;

    fn try_from(value: TimelineElementMapping) -> Result<Self, Self::Error> {
        let segment = PositiveTimeDelta::new(value.segment).ok_or(
            CoreRestoreError::NotPositiveTimeDelta {
                details: "Segment in timeline element must be positive".into(),
            },
        )?;
        let buffer =
            PositiveTimeDelta::new(value.buffer).ok_or(CoreRestoreError::NotPositiveTimeDelta {
                details: "Buffer in timeline element must be positive".into(),
            })?;

        Ok(Self {
            id: value.id,
            name: value.name,
            note: value.note,
            segment,
            buffer,
        })
    }
}
