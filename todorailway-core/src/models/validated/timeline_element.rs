use chrono::{DateTime, Utc};
use todorailway_contracts::{RawBuffer, RawSegment, RawTimelineElement, TimelineElementStatus};
use uuid::Uuid;

use crate::models::time::{TimeManager, TimeManagerRawParts, TimeRange};

#[derive(Debug, Clone)]
pub(crate) enum ValidatedTimelineElement {
    Segment(ValidatedSegment),
    Buffer(ValidatedBuffer),
}
impl ValidatedTimelineElement {
    // ----------------------
    // Raw書き出し
    // ----------------------
    pub(crate) fn into_raw(self) -> RawTimelineElement {
        match self {
            Self::Segment(s) => {
                let TimeManagerRawParts {
                    planned_start,
                    planned_end,
                    actual_start,
                    actual_end,
                    delay_reason,
                } = s.time_manager.into_raw();

                RawTimelineElement::Segment(RawSegment {
                    id: s.id,
                    name: s.name,
                    note: s.note,
                    planned_start_time: planned_start,
                    planned_end_time: planned_end,
                    actual_start_time: actual_start,
                    actual_end_time: actual_end,
                    delay_reason,
                    timeline_element_status: s.timeline_element_status,
                    updated_at: s.updated_at,
                })
            }
            Self::Buffer(b) => {
                let (p_start, p_end) = b.planned_time_range.into_raw();
                RawTimelineElement::Buffer(RawBuffer {
                    id: b.id,
                    name: b.name,
                    timeline_element_status: b.timeline_element_status,
                    planned_start_time: p_start,
                    planned_end_time: p_end,
                })
            }
        }
    }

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
pub(crate) struct ValidatedSegment {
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
pub(crate) struct ValidatedBuffer {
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

impl From<&ValidatedTimelineElement> for RawTimelineElement {
    fn from(validated: &ValidatedTimelineElement) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => {
                let tm = s.time_manager();

                Self::Segment(RawSegment {
                    id: *s.id(),
                    name: s.name().to_string(),
                    note: s.note().map(|note| note.to_string()),
                    planned_start_time: tm.planned().start_and_end().0,
                    planned_end_time: tm.planned().start_and_end().1,
                    actual_start_time: tm.actual().map(|t| t.start_and_end().0),
                    actual_end_time: tm.actual().map(|t| t.start_and_end().1),
                    delay_reason: tm.delay_reason().map(|r| r.to_string()),
                    timeline_element_status: s.timeline_element_status().clone(),
                    updated_at: s.updated_at().copied(),
                })
            }
            ValidatedTimelineElement::Buffer(b) => Self::Buffer(RawBuffer {
                id: *b.id(),
                name: b.name().map(|name| name.to_string()),
                timeline_element_status: b.timeline_element_status().clone(),
                planned_start_time: b.planned_time_range().start_and_end().0,
                planned_end_time: b.planned_time_range().start_and_end().1,
            }),
        }
    }
}
