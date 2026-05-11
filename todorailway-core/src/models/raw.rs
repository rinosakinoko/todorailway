use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

use crate::models::validated::{
    ValidatedSchedule, ValidatedTask, ValidatedTimeManager, ValidatedTimeRange,
    ValidatedTimelineElement, ValidatedTrainPath,
};

// Raw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawSchedule {
    pub id: Uuid,
    pub version: i64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths: Vec<RawTrainPath>,
    pub tasks: Vec<RawTask>,
}

impl From<ValidatedSchedule> for RawSchedule {
    fn from(validated: ValidatedSchedule) -> Self {
        RawSchedule {
            id: *validated.key().schedule_uuid(),
            version: validated.key().version_value(),
            name: validated.name().to_string(),
            note: validated.note().map(|note| note.to_string()),
            is_archived: validated.is_archived(),
            updated_at: validated.updated_at().copied(),
            train_paths: validated
                .train_paths()
                .map(|p| RawTrainPath::from(p.clone()))
                .collect(),
            tasks: validated
                .tasks()
                .map(|t| RawTask::from(t.clone()))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawTrainPath {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<RawTimelineElement>,
}

impl From<ValidatedTrainPath> for RawTrainPath {
    fn from(validated: ValidatedTrainPath) -> Self {
        RawTrainPath {
            id: *validated.id(),
            name: validated.name().to_string(),
            train_type: validated.train_type().clone(),
            updated_at: validated.updated_at().copied(),
            timeline_elements: validated
                .timeline_elements()
                .map(|e| RawTimelineElement::from(e.clone()))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum RawTimelineElement {
    Segment(RawSegment),
    Buffer(RawBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl RawTimelineElement {
    pub fn get_planned(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            RawTimelineElement::Segment(s) => (s.planned_start_time, s.planned_end_time),
            RawTimelineElement::Buffer(b) => (b.planned_start_time, b.planned_end_time),
        }
    }
    pub fn id(&self) -> Uuid {
        match self {
            RawTimelineElement::Segment(s) => s.id,
            RawTimelineElement::Buffer(b) => b.id,
        }
    }
}

impl From<ValidatedTimelineElement> for RawTimelineElement {
    fn from(validated: ValidatedTimelineElement) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => {
                let TimeManagerRawParts {
                    planned_start,
                    planned_end,
                    actual_start,
                    actual_end,
                    delay_reason,
                } = validated_time_manager_to_raw_parts(s.time_manager());

                RawTimelineElement::Segment(RawSegment {
                    id: *s.id(),
                    name: s.name().to_string(),
                    note: s.note().map(|note| note.to_string()),
                    planned_start_time: planned_start,
                    planned_end_time: planned_end,
                    actual_start_time: actual_start,
                    actual_end_time: actual_end,
                    delay_reason,
                    updated_at: s.updated_at().copied(),
                })
            }
            ValidatedTimelineElement::Buffer(b) => {
                let (p_start, p_end) = validated_time_range_to_raw_parts(b.planned_time_range());
                RawTimelineElement::Buffer(RawBuffer {
                    id: *b.id(),
                    name: b.name().map(|name| name.to_string()),
                    planned_start_time: p_start,
                    planned_end_time: p_end,
                })
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RawSegment {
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
pub struct RawBuffer {
    pub id: Uuid,
    pub name: Option<String>,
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
    pub segment_id: Option<Uuid>,
}

impl From<ValidatedTask> for RawTask {
    fn from(validated: ValidatedTask) -> Self {
        RawTask {
            id: *validated.id(),
            title: validated.title().to_string(),
            note: validated.note().map(|note| note.to_string()),
            task_status: validated.task_status().clone(),
            category_tag: validated.category_tag().copied(),
            updated_at: validated.updated_at().copied(),
            segment_id: validated.segment_id().copied(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TimeManagerRawParts {
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
    pub actual_start: Option<DateTime<Utc>>,
    pub actual_end: Option<DateTime<Utc>>,
    pub delay_reason: Option<String>,
}

// &self -> (start, end)
pub fn validated_time_range_to_raw_parts(
    validated: &ValidatedTimeRange,
) -> (DateTime<Utc>, DateTime<Utc>) {
    (validated.start(), validated.end())
}

pub fn validated_time_manager_to_raw_parts(
    validated: &ValidatedTimeManager,
) -> TimeManagerRawParts {
    let (p_start, p_end) = validated_time_range_to_raw_parts(validated.planned());
    let actual = validated.actual().map(validated_time_range_to_raw_parts);

    // 学習メモ：返り値が複雑になるのならば、構造体として定義してしまおう。
    TimeManagerRawParts {
        planned_start: p_start,
        planned_end: p_end,
        actual_start: actual.map(|a| a.0),
        actual_end: actual.map(|a| a.1),
        delay_reason: validated.delay_reason().map(|r| r.to_string()),
    }
}
