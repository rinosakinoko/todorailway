use crate::models::common::*;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ======================================
// ========== 1. Raw data type ==========
// ======================================
// Raw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawActiveSchedule {
    pub id: Uuid,
    pub schedule_name: String,
    pub note: Option<String>,
    pub active_date: NaiveDate,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub staffs: Vec<RawActiveStaff>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawActiveStaff {
    pub id: Uuid,
    pub staff_name: String,
    pub type_name: TypeName,
    pub updated_at: Option<DateTime<Utc>>,
    pub segments: Vec<RawActiveTimelineElement>,
    #[serde(skip_serializing)]
    pub planned_start_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing)]
    pub planned_end_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum RawActiveTimelineElement {
    Segment(RawActiveSegment),
    Buffer(RawActiveBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl RawActiveTimelineElement {
    pub fn get_planned_time(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            RawActiveTimelineElement::Segment(s) => (s.planned_start_time, s.planned_end_time),
            RawActiveTimelineElement::Buffer(b) => (b.planned_start_time, b.planned_end_time),
        }
    }
    pub fn get_id(&self) -> Uuid {
        match self {
            RawActiveTimelineElement::Segment(s) => s.id,
            RawActiveTimelineElement::Buffer(b) => b.id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawActiveSegment {
    pub id: Uuid,
    pub segment_name: String,
    pub note: Option<String>,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
    pub actual_start_time: Option<DateTime<Utc>>,
    pub actual_end_time: Option<DateTime<Utc>>,
    pub delay_reason: Option<String>,
    pub segment_status: SegmentStatus,
    pub updated_at: Option<DateTime<Utc>>,
    pub tasks: Vec<RawActiveTask>, // empty許容である点に注意！
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawActiveBuffer {
    pub id: Uuid,
    pub buffer_name: Option<String>,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
    pub actual_start_time: Option<DateTime<Utc>>,
    pub actual_end_time: Option<DateTime<Utc>>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawActiveTask {
    pub id: Uuid,
    pub active_segment_id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub task_status: TaskStatus,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
}
