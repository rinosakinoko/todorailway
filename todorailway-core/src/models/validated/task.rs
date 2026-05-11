use chrono::{DateTime, Utc};
use todorailway_types::TaskStatus;
use uuid::Uuid;

use crate::{models::raw::RawTask, CoreError};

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
    pub fn new(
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
    pub fn id(&self) -> &Uuid {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn segment_id(&self) -> Option<&Uuid> {
        self.segment_id.as_ref()
    }
    pub fn task_status(&self) -> &TaskStatus {
        &self.task_status
    }
    pub fn category_tag(&self) -> Option<&i32> {
        self.category_tag.as_ref()
    }
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }

    // ----------------------
    // セッター
    // ----------------------
    pub fn set_status_pending(&mut self) {
        self.task_status = TaskStatus::Pending;
    }
    pub fn set_status_completed(&mut self, now: DateTime<Utc>) {
        self.task_status = TaskStatus::Completed { completed_at: now };
    }
    pub fn set_status_canceled(&mut self, now: DateTime<Utc>) {
        self.task_status = TaskStatus::Canceled { canceled_at: now };
    }
}

impl TryFrom<RawTask> for ValidatedTask {
    type Error = CoreError;

    fn try_from(raw: RawTask) -> Result<Self, Self::Error> {
        Ok(Self::new(
            raw.id,
            raw.title,
            raw.note,
            raw.segment_id,
            raw.task_status,
            raw.category_tag,
            raw.updated_at,
        ))
    }
}
