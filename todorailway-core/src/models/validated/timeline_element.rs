use chrono::{DateTime, Utc};
use todorailway_types::TimelineElementStatus;
use uuid::Uuid;

use crate::validated::{ValidatedTimeManager, ValidatedTimeRange};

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
    pub fn timeline_element_status(&self) -> &TimelineElementStatus {
        match self {
            ValidatedTimelineElement::Segment(s) => s.timeline_element_status(),
            ValidatedTimelineElement::Buffer(b) => b.timeline_element_status(),
        }
    }
    pub fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        match self {
            ValidatedTimelineElement::Segment(s) => s.timeline_element_status_mut(),
            ValidatedTimelineElement::Buffer(b) => b.timeline_element_status_mut(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedSegment {
    id: Uuid,
    name: String,
    note: Option<String>,
    time_manager: ValidatedTimeManager,
    timeline_element_status: TimelineElementStatus,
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
        timeline_element_status: TimelineElementStatus,
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            name,
            note,
            time_manager,
            timeline_element_status,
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
    pub fn timeline_element_status(&self) -> &TimelineElementStatus {
        &self.timeline_element_status
    }
    pub fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        &mut self.timeline_element_status
    }
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: Uuid,
    name: Option<String>,
    planned_time_range: ValidatedTimeRange,
    timeline_element_status: TimelineElementStatus,
}
impl ValidatedBuffer {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        id: Uuid,
        name: Option<String>,
        planned_time_range: ValidatedTimeRange,
        timeline_element_status: TimelineElementStatus,
    ) -> Self {
        Self {
            id,
            name,
            planned_time_range,
            timeline_element_status,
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
    pub fn timeline_element_status(&self) -> &TimelineElementStatus {
        &self.timeline_element_status
    }
    pub fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        &mut self.timeline_element_status
    }
}
