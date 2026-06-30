use todorailway_types::TimelineElementId;

use crate::edit_session::models::validated::time::PositiveTimeDelta;

#[derive(Debug, Clone)]
pub struct ValidatedTimelineElement(pub ValidatedSegment, pub ValidatedBuffer);
impl ValidatedTimelineElement {
    pub fn segment(&self) -> &ValidatedSegment {
        &self.0
    }
    pub fn buffer(&self) -> &ValidatedBuffer {
        &self.1
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedSegment {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    duration: PositiveTimeDelta,
}
impl ValidatedSegment {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        id: TimelineElementId,
        name: String,
        note: Option<String>,
        duration: PositiveTimeDelta,
    ) -> Self {
        Self {
            id,
            name,
            note,
            duration,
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
    pub fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}
#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: PositiveTimeDelta,
}
impl ValidatedBuffer {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(id: TimelineElementId, name: Option<String>, duration: PositiveTimeDelta) -> Self {
        Self { id, name, duration }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
