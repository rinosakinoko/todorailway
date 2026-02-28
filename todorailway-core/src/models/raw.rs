use crate::{
    error::{CoreError, ProcessError},
    models::{
        common::*,
        validated::{
            ValidatedSchedule, ValidatedTask, ValidatedTimelineElement, ValidatedTrainPath,
        },
    },
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

// ======================================
// ========== 1. Raw data type ==========
// ======================================
// Raw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/raw.ts")]
#[serde(rename_all = "camelCase")]
pub struct RawSchedule {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths: Vec<RawTrainPath>,
    pub tasks: Vec<RawTask>,
}
impl RawSchedule {
    pub fn from_json(json: &str) -> Result<Self, CoreError> {
        let raw: Self = serde_json::from_str(json).map_err(ProcessError::from)?;
        Ok(raw)
    }
}

impl From<&ValidatedSchedule> for RawSchedule {
    fn from(validated: &ValidatedSchedule) -> Self {
        Self {
            id: *validated.id(),
            name: validated.name().to_string(),
            note: validated.note().map(|note| note.to_string()),
            is_archived: validated.is_archived(),
            updated_at: validated.updated_at().copied(),
            train_paths: validated.train_paths().map(Into::into).collect(),
            tasks: validated.tasks().map(Into::into).collect(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/raw.ts")]
#[serde(rename_all = "camelCase")]
pub struct RawTrainPath {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<RawTimelineElement>,
}
impl From<&ValidatedTrainPath> for RawTrainPath {
    fn from(validated: &ValidatedTrainPath) -> Self {
        Self {
            id: *validated.id(),
            name: validated.name().to_string(),
            train_type: validated.train_type().clone(),
            updated_at: validated.updated_at().copied(),
            timeline_elements: validated.timeline_elements().map(Into::into).collect(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/raw.ts")]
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

impl From<&ValidatedTimelineElement> for RawTimelineElement {
    fn from(validated: &ValidatedTimelineElement) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => {
                let tm = s.time_manager();

                Self::Segment(RawSegment {
                    id: *s.id(),
                    name: s.name().to_string(),
                    note: s.note().map(|note| note.to_string()),
                    planned_start_time: tm.planned().start_and_end().0,
                    planned_end_time: tm.planned().start_and_end().1,
                    actual_start_time: tm.actual().map(|t| t.start_and_end().0),
                    actual_end_time: tm.actual().map(|t| t.start_and_end().1),
                    delay_reason: tm.delay_reason().map(|r| r.to_string()),
                    timeline_element_status: s.timeline_element_status().clone(),
                    updated_at: s.updated_at().copied(),
                })
            }
            ValidatedTimelineElement::Buffer(b) => Self::Buffer(RawBuffer {
                id: *b.id(),
                name: b.name().map(|name| name.to_string()),
                timeline_element_status: b.timeline_element_status().clone(),
                planned_start_time: b.planned_time_range().start_and_end().0,
                planned_end_time: b.planned_time_range().start_and_end().1,
            }),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/raw.ts")]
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
    pub timeline_element_status: TimelineElementStatus,
    pub updated_at: Option<DateTime<Utc>>,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/raw.ts")]
#[serde(rename_all = "camelCase")]
pub struct RawBuffer {
    pub id: Uuid,
    pub name: Option<String>,
    pub timeline_element_status: TimelineElementStatus,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/raw.ts")]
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
impl From<&ValidatedTask> for RawTask {
    fn from(validated: &ValidatedTask) -> Self {
        Self {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_bindings() {
        let conf = ts_rs::Config::new();
        // 各構造体の export_all() を呼ぶことで、
        // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
        RawSchedule::export_all(&conf).expect("TS bindings export failed");
    }
}
