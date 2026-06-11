use chrono::{DateTime, Utc};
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
