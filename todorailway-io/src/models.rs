use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

// Db系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbSchedule {
    pub id: Uuid,
    pub version: i64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths: Vec<DbTrainPath>,
    pub tasks: Vec<DbTask>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbTrainPath {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<DbTimelineElement>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum DbTimelineElement {
    Segment(DbSegment),
    Buffer(DbBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl DbTimelineElement {
    pub fn get_planned(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            DbTimelineElement::Segment(s) => (s.start_time, s.end_time),
            DbTimelineElement::Buffer(b) => (b.start_time, b.end_time),
        }
    }
    pub fn id(&self) -> Uuid {
        match self {
            DbTimelineElement::Segment(s) => s.id,
            DbTimelineElement::Buffer(b) => b.id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbSegment {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbBuffer {
    pub id: Uuid,
    pub name: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DbTask {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
    pub segment_id: Option<Uuid>,
}
