use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::common::TaskStatus;

#[derive(Debug, Clone)]
pub struct ValidatedTask {
    id: Uuid,
    title: String,
    note: Option<String>,
    segment_id: Option<Uuid>,
    task_status: TaskStatus,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedTask {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
        id: Uuid,
        title: String,
        note: Option<String>,
        segment_id: Option<Uuid>,
        task_status: TaskStatus,
        category_tag: Option<i32>, // 準備工事
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            title,
            note,
            segment_id,
            task_status,
            category_tag,
            updated_at,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn title(&self) -> &str {
        &self.title
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn segment_id(&self) -> Option<&Uuid> {
        self.segment_id.as_ref()
    }
    pub(crate) fn task_status(&self) -> &TaskStatus {
        &self.task_status
    }
    pub(crate) fn task_status_mut(&mut self) -> &mut TaskStatus {
        &mut self.task_status
    }
    pub(crate) fn category_tag(&self) -> Option<&i32> {
        self.category_tag.as_ref()
    }
    pub(crate) fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}
