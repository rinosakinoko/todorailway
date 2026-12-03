use crate::{ScheduleView, SerializableUtc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

pub type ScheduleAndExecutionSet = (
    ScheduleExecutionView,
    Vec<ScheduleExecutionEvent>,
    ScheduleView,
);

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleAndExecution {
    pub schedule: ScheduleView,
    pub execution: Option<(ScheduleExecutionView, Vec<ScheduleExecutionEvent>)>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleExecutionView {
    pub execution_id: Uuid,
    pub schedule_id: Uuid,
    pub schedule_version: u64,
    pub state: ExecutionState,
    pub started_unix_ms: SerializableUtc,
    pub finished_unix_ms: Option<SerializableUtc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub enum ExecutionState {
    Running,
    Paused,
    Completed,
    Cancelled,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleExecutionEvent {
    pub event_id: Uuid,
    pub occurred_unix_ms: SerializableUtc,
    pub event_type: ScheduleExecutionEventType,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub enum ScheduleExecutionEventType {
    SegmentStart {
        train_path_id: Uuid,
        timeline_element_id: Uuid,
    },
    BufferStart {
        train_path_id: Uuid,
        timeline_element_id: Uuid,
    },
    TimelineElementComplete {
        train_path_id: Uuid,
        timeline_element_id: Uuid,
    },
    TaskComplete {
        train_path_id: Uuid,
        timeline_element_id: Uuid,
        task_id: Uuid,
    },
    Pause,
    Resume,
    Cancel,
    Finish,
}
