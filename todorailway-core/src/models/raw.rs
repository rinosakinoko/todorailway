use crate::{error::ProcessError, models::common::*};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ======================================
// ========== 1. Raw data type ==========
// ======================================
// Raw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawSchedule {
    pub id: Uuid,
    pub schedule_name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths: Vec<RawTrainPath>,
}
impl RawSchedule {
    pub fn from_json(json: &str) -> Result<Self, ProcessError> {
        let raw: Self = serde_json::from_str(json)?;
        Ok(raw)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawTrainPath {
    pub id: Uuid,
    pub train_path_name: String,
    pub type_name: TypeName,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<RawTimelineElement>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum RawTimelineElement {
    Segment(RawSegment),
    Buffer(RawBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl RawTimelineElement {
    pub fn get_planned_time(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            RawTimelineElement::Segment(s) => (s.planned_start_time, s.planned_end_time),
            RawTimelineElement::Buffer(b) => (b.planned_start_time, b.planned_end_time),
        }
    }
    pub fn get_id(&self) -> Uuid {
        match self {
            RawTimelineElement::Segment(s) => s.id,
            RawTimelineElement::Buffer(b) => b.id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawSegment {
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
    pub tasks: Vec<RawTask>, // empty許容である点に注意！
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawBuffer {
    pub id: Uuid,
    pub buffer_name: Option<String>,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawTask {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub task_status: TaskStatus,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
}
