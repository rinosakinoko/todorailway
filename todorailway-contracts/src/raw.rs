use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TaskStatus, TimelineElementStatus, TrainType};
use ts_rs::TS;
use uuid::Uuid;
// ⚠️変換ロジックなどをcontractsに置いて、エラーがApiErrorになると、backendがApiErrorを抱えることになり、依存関係が逆転してしまう。そのため、Raw::from_jsonなどは、coreに置いています

// Raw系の構造体はとりあえずデータを保存しておく器であるから、フィールドはプライベートにしても問題ない。むしろそのほうが使い勝手がいいよ。
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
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

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct RawTrainPath {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub updated_at: Option<DateTime<Utc>>,
    pub timeline_elements: Vec<RawTimelineElement>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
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

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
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
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct RawBuffer {
    pub id: Uuid,
    pub name: Option<String>,
    pub timeline_element_status: TimelineElementStatus,
    pub planned_start_time: DateTime<Utc>,
    pub planned_end_time: DateTime<Utc>,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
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
