use chrono::{DateTime, Utc};
use todorailway_types::{TaskId, TimelineElementId};

use crate::models::{raw::RawTask, validated::ValidatedModelError};

#[derive(Debug, Clone)]
pub struct ValidatedTask {
    id: TaskId,
    title: String,
    note: Option<String>,
    segment_id: Option<TimelineElementId>,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedTask {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        id: TaskId,
        title: String,
        note: Option<String>,
        segment_id: Option<TimelineElementId>,
        category_tag: Option<i32>, // 準備工事
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            title,
            note,
            segment_id,
            category_tag,
            updated_at,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &TaskId {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn segment_id(&self) -> Option<&TimelineElementId> {
        self.segment_id.as_ref()
    }

    pub fn category_tag(&self) -> Option<&i32> {
        self.category_tag.as_ref()
    }
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }

    // ----------------------
}

impl TryFrom<RawTask> for ValidatedTask {
    type Error = ValidatedModelError;

    fn try_from(raw: RawTask) -> Result<Self, Self::Error> {
        Ok(Self::new(
            raw.id,
            raw.title,
            raw.note,
            raw.segment_id,
            raw.category_tag,
            raw.updated_at,
        ))
    }
}
