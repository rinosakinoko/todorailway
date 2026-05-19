use chrono::{DateTime, Utc};
use todorailway_types::TimelineElementId;

use crate::models::{
    raw::{RawBuffer, RawSegment, RawTimelineElement},
    validated::{ValidatedModelError, ValidatedTimeRange},
};

#[derive(Debug, Clone)]
pub enum ValidatedTimelineElement {
    Segment(ValidatedSegment),
    Buffer(ValidatedBuffer),
}
impl ValidatedTimelineElement {
    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &TimelineElementId {
        match self {
            ValidatedTimelineElement::Segment(s) => s.id(),
            ValidatedTimelineElement::Buffer(b) => b.id(),
        }
    }
    pub fn time_range(&self) -> &ValidatedTimeRange {
        match self {
            ValidatedTimelineElement::Segment(s) => s.time_range(),
            ValidatedTimelineElement::Buffer(b) => b.time_range(),
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            ValidatedTimelineElement::Segment(s) => Some(s.name()),
            ValidatedTimelineElement::Buffer(b) => b.name(),
        }
    }
}

impl TryFrom<RawTimelineElement> for ValidatedTimelineElement {
    type Error = ValidatedModelError;
    fn try_from(raw_element: RawTimelineElement) -> Result<Self, Self::Error> {
        let validated = match raw_element {
            RawTimelineElement::Segment(s) => {
                let validated_segment = ValidatedSegment::try_from(s)?;
                ValidatedTimelineElement::Segment(validated_segment)
            }
            RawTimelineElement::Buffer(b) => {
                let validated_buffer = ValidatedBuffer::try_from(b)?;
                ValidatedTimelineElement::Buffer(validated_buffer)
            }
        };
        Ok(validated)
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedSegment {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    time_range: ValidatedTimeRange,
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedSegment {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        id: TimelineElementId,
        name: String,
        note: Option<String>,
        time_range: ValidatedTimeRange,
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            name,
            note,
            time_range,
            updated_at,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn time_range(&self) -> &ValidatedTimeRange {
        &self.time_range
    }

    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}
impl TryFrom<RawSegment> for ValidatedSegment {
    type Error = ValidatedModelError;

    /// ## Errors
    /// - time_rangeが不正な場合、ValidatedTimeRange::newからのエラーを返す。
    fn try_from(raw_segment: RawSegment) -> Result<Self, Self::Error> {
        let time_range = ValidatedTimeRange::new(raw_segment.start_time, raw_segment.end_time)?;

        Ok(Self::new(
            raw_segment.id,
            raw_segment.name,
            raw_segment.note,
            time_range,
            raw_segment.updated_at,
        ))
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: TimelineElementId,
    name: Option<String>,
    time_range: ValidatedTimeRange,
}
impl ValidatedBuffer {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        id: TimelineElementId,
        name: Option<String>,
        time_range: ValidatedTimeRange,
    ) -> Self {
        Self {
            id,
            name,
            time_range,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub fn time_range(&self) -> &ValidatedTimeRange {
        &self.time_range
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

impl TryFrom<RawBuffer> for ValidatedBuffer {
    type Error = ValidatedModelError;
    fn try_from(raw_buffer: RawBuffer) -> Result<Self, Self::Error> {
        let planned = ValidatedTimeRange::new(raw_buffer.start_time, raw_buffer.end_time)?;
        Ok(Self::new(raw_buffer.id, raw_buffer.name, planned))
    }
}
