use core::time;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    raw::{RawBuffer, RawSegment, RawTimelineElement},
    validated::{ValidatedTimeManager, ValidatedTimeRange},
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
    pub fn id(&self) -> &Uuid {
        match self {
            ValidatedTimelineElement::Segment(s) => s.id(),
            ValidatedTimelineElement::Buffer(b) => b.id(),
        }
    }
    pub fn planned_time_range(&self) -> &ValidatedTimeRange {
        match self {
            ValidatedTimelineElement::Segment(s) => s.time_manager().planned(),
            ValidatedTimelineElement::Buffer(b) => b.planned_time_range(),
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
    type Error = crate::CoreError;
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
    id: Uuid,
    name: String,
    note: Option<String>,
    time_manager: ValidatedTimeManager,
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedSegment {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        id: Uuid,
        name: String,
        note: Option<String>,
        time_manager: ValidatedTimeManager,
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            name,
            note,
            time_manager,
            updated_at,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &Uuid {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn time_manager(&self) -> &ValidatedTimeManager {
        &self.time_manager
    }
    pub fn time_manager_mut(&mut self) -> &mut ValidatedTimeManager {
        &mut self.time_manager
    }

    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}
impl TryFrom<RawSegment> for ValidatedSegment {
    type Error = crate::CoreError;
    fn try_from(raw_segment: RawSegment) -> Result<Self, Self::Error> {
        let planned =
            ValidatedTimeRange::new(raw_segment.planned_start_time, raw_segment.planned_end_time)?;
        let time_manager = ValidatedTimeManager::new(planned, None, None);
        Ok(Self::new(
            raw_segment.id,
            raw_segment.name,
            raw_segment.note,
            time_manager,
            raw_segment.updated_at,
        ))
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: Uuid,
    name: Option<String>,
    planned_time_range: ValidatedTimeRange,
}
impl ValidatedBuffer {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(id: Uuid, name: Option<String>, planned_time_range: ValidatedTimeRange) -> Self {
        Self {
            id,
            name,
            planned_time_range,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &Uuid {
        &self.id
    }
    pub fn planned_time_range(&self) -> &ValidatedTimeRange {
        &self.planned_time_range
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

impl TryFrom<RawBuffer> for ValidatedBuffer {
    type Error = crate::CoreError;
    fn try_from(raw_buffer: RawBuffer) -> Result<Self, Self::Error> {
        let planned =
            ValidatedTimeRange::new(raw_buffer.planned_start_time, raw_buffer.planned_end_time)?;
        Ok(Self::new(raw_buffer.id, raw_buffer.name, planned))
    }
}
