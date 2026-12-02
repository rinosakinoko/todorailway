use crate::SerializableUtc;
use serde::{Deserialize, Serialize};
use todorailway_types::{
    ScheduleKey, TaskId, TaskStatus, TimelineElementId, TrainPathId, TrainType,
};
use ts_rs::TS;

use crate::DispatchCommandCandidate;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DispatchSessionInfo {
    pub dispatcher_view: DispatcherView,
    pub available_commands: Vec<DispatchCommandCandidate>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DispatcherView {
    #[serde(rename_all = "camelCase")]
    BeforeDeparture {
        schedule: ScheduleDispatchView,
        next_train_path: TrainPathDispatchView,
        following_train_paths: Vec<TrainPathDispatchView>,
    },
    #[serde(rename_all = "camelCase")]
    Running {
        schedule: ScheduleDispatchView,
        train_path: TrainPathDispatchView,
        following_train_paths: Vec<TrainPathDispatchView>,
        activated_timeline_element: ActivatedTimelineElementView,
        following_timeline_elements: Vec<TimelineElementDispatchView>,
        tasks: Vec<TaskDispatchView>,
    },
    #[serde(rename_all = "camelCase")]
    Finished { schedule: ScheduleDispatchView },
}
impl DispatcherView {
    pub fn schedule_key(&self) -> ScheduleKey {
        match self {
            DispatcherView::BeforeDeparture { schedule, .. } => schedule.key,
            DispatcherView::Running { schedule, .. } => schedule.key,
            DispatcherView::Finished { schedule } => schedule.key,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleDispatchView {
    pub key: ScheduleKey,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathDispatchView {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub start: SerializableUtc,
    pub end: SerializableUtc,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub struct ActivatedTimelineElementView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment_start: SerializableUtc,
    pub segment_started: SerializableUtc,
    pub buffer_start: SerializableUtc,
    pub buffer_started: Option<SerializableUtc>,
    pub end: SerializableUtc,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub struct TimelineElementDispatchView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment_start: SerializableUtc,
    pub buffer_start: SerializableUtc,
    pub end: SerializableUtc,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TaskDispatchView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
    pub status: TaskStatus,
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn export_bindings() {
        let conf = ts_rs::Config::new();
        DispatchSessionInfo::export_all(&conf).expect("TS bindings export failed");
    }
}
