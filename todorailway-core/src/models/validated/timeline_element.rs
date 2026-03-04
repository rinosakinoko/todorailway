use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    common::TimelineElementStatus,
    models::time::{TimeManager, TimeManagerRawParts, TimeRange},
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
    pub(crate) fn id(&self) -> &Uuid {
        match self {
            ValidatedTimelineElement::Segment(s) => s.id(),
            ValidatedTimelineElement::Buffer(b) => b.id(),
        }
    }
    pub(crate) fn planned_time_range(&self) -> &TimeRange {
        match self {
            ValidatedTimelineElement::Segment(s) => s.time_manager().planned(),
            ValidatedTimelineElement::Buffer(b) => b.planned_time_range(),
        }
    }

    pub(crate) fn name(&self) -> Option<&str> {
        match self {
            ValidatedTimelineElement::Segment(s) => Some(s.name()),
            ValidatedTimelineElement::Buffer(b) => b.name(),
        }
    }
    pub(crate) fn timeline_element_status(&self) -> &TimelineElementStatus {
        match self {
            ValidatedTimelineElement::Segment(s) => s.timeline_element_status(),
            ValidatedTimelineElement::Buffer(b) => b.timeline_element_status(),
        }
    }
    pub(crate) fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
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
    time_manager: TimeManager,
    timeline_element_status: TimelineElementStatus,
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedSegment {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
        id: Uuid,
        name: String,
        note: Option<String>,
        time_manager: TimeManager,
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
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn time_manager(&self) -> &TimeManager {
        &self.time_manager
    }
    pub(crate) fn time_manager_mut(&mut self) -> &mut TimeManager {
        &mut self.time_manager
    }
    pub(crate) fn timeline_element_status(&self) -> &TimelineElementStatus {
        &self.timeline_element_status
    }
    pub(crate) fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        &mut self.timeline_element_status
    }
    pub(crate) fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: Uuid,
    name: Option<String>,
    planned_time_range: TimeRange,
    timeline_element_status: TimelineElementStatus,
}
impl ValidatedBuffer {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
        id: Uuid,
        name: Option<String>,
        planned_time_range: TimeRange,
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
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn planned_time_range(&self) -> &TimeRange {
        &self.planned_time_range
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn timeline_element_status(&self) -> &TimelineElementStatus {
        &self.timeline_element_status
    }
    pub(crate) fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        &mut self.timeline_element_status
    }
}
