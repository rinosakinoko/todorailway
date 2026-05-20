use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId, TrainType,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoSchedule {
    pub id: ScheduleId,
    pub version: ScheduleVersionId,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths: Vec<IoTrainPath>,
    pub tasks: Vec<IoTask>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTrainPath {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<IoTimelineElement>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum IoTimelineElement {
    Segment(IoSegment),
    Buffer(IoBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl IoTimelineElement {
    pub fn get_planned(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            IoTimelineElement::Segment(s) => (s.start_time, s.end_time),
            IoTimelineElement::Buffer(b) => (b.start_time, b.end_time),
        }
    }
    pub fn id(&self) -> TimelineElementId {
        match self {
            IoTimelineElement::Segment(s) => s.id,
            IoTimelineElement::Buffer(b) => b.id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoSegment {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoBuffer {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTask {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
    pub segment_id: Option<TimelineElementId>,
}
