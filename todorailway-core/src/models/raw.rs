use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId, TrainType,
};

use crate::models::validated::{
    ValidatedSchedule, ValidatedTask, ValidatedTimeRange, ValidatedTimelineElement,
    ValidatedTrainPath,
};

// Raw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawSchedule {
    pub id: ScheduleId,
    pub version: ScheduleVersionId,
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
            id: *validated.key().schedule_id(),
            version: *validated.key().version(),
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

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawTrainPath {
    pub id: TrainPathId,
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

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum RawTimelineElement {
    Segment(RawSegment),
    Buffer(RawBuffer),
}

/// ヘルパー関数の導入によるミス予防
impl RawTimelineElement {
    pub fn get_planned(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            RawTimelineElement::Segment(s) => (s.start_time, s.end_time),
            RawTimelineElement::Buffer(b) => (b.start_time, b.end_time),
        }
    }
    pub fn id(&self) -> TimelineElementId {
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
                let (start, end) = validated_time_range_to_raw_parts(s.time_range());

                RawTimelineElement::Segment(RawSegment {
                    id: *s.id(),
                    name: s.name().to_string(),
                    note: s.note().map(|note| note.to_string()),
                    start_time: start,
                    end_time: end,

                    updated_at: s.updated_at().copied(),
                })
            }
            ValidatedTimelineElement::Buffer(b) => {
                let (start, end) = validated_time_range_to_raw_parts(b.time_range());
                RawTimelineElement::Buffer(RawBuffer {
                    id: *b.id(),
                    name: b.name().map(|name| name.to_string()),
                    start_time: start,
                    end_time: end,
                })
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawSegment {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawBuffer {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawTask {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub category_tag: Option<i32>, // 準備工事
    pub updated_at: Option<DateTime<Utc>>,
    pub segment_id: Option<TimelineElementId>,
}

impl From<ValidatedTask> for RawTask {
    fn from(validated: ValidatedTask) -> Self {
        RawTask {
            id: *validated.id(),
            title: validated.title().to_string(),
            note: validated.note().map(|note| note.to_string()),
            category_tag: validated.category_tag().copied(),
            updated_at: validated.updated_at().copied(),
            segment_id: validated.segment_id().copied(),
        }
    }
}

// &self -> (start, end)
pub fn validated_time_range_to_raw_parts(
    validated: &ValidatedTimeRange,
) -> (DateTime<Utc>, DateTime<Utc>) {
    (validated.start(), validated.end())
}
