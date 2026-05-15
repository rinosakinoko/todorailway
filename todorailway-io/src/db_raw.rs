use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

// DbRaw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbRawSchedule {
    pub id: Uuid,
    pub version: i64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths: Vec<DbRawTrainPath>,
    pub tasks: Vec<DbRawTask>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbRawTrainPath {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<DbRawTimelineElement>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum DbRawTimelineElement {
    Segment(DbRawSegment),
    Buffer(DbRawBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl DbRawTimelineElement {
    pub fn get_planned(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            DbRawTimelineElement::Segment(s) => (s.planned_start_time, s.planned_end_time),
            DbRawTimelineElement::Buffer(b) => (b.planned_start_time, b.planned_end_time),
        }
    }
    pub fn id(&self) -> Uuid {
        match self {
            DbRawTimelineElement::Segment(s) => s.id,
            DbRawTimelineElement::Buffer(b) => b.id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbRawSegment {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
    pub actual_start_time: Option<DateTime<Utc>>,
    pub actual_end_time: Option<DateTime<Utc>>,
    pub delay_reason: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbRawBuffer {
    pub id: Uuid,
    pub name: Option<String>,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbRawTask {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub task_status: TaskStatus,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
    pub segment_id: Option<Uuid>,
}
