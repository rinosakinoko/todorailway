use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

use crate::SecDelta;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleList {
    pub draft_template_schedules: Vec<DraftTemplateScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleSummary {
    pub draft_template_schedule_id: Uuid,
    pub template_schedule_id_source: Uuid,
    pub name: String,
    pub start_time: NaiveTime,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleView {
    pub schedule_id: Uuid,
    pub draft_id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum TemplateTrainPathOrSpaceTimeForDraftView {
    TrainPath {
        view: TemplateTrainPathViewForDraft,
    },
    DeletedTrainPath {
        id: Uuid,
    },
    SpaceTime {
        duration_sec: SecDelta,
        id_key: Uuid,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TemplateTrainPathViewForDraft {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementViewForDraft>,
    pub cached_duration_sec: SecDelta,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TemplateTimelineElementViewForDraft {
    pub name: String,
    pub note: Option<String>,
    pub segment: SecDelta,
    pub buffer: SecDelta,
}
