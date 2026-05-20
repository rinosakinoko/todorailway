use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    ScheduleKey, TaskId, TaskStatus, TimelineElementId, TrainPathId, TrainType,
};
use ts_rs::TS;

use crate::{ApiError, DispatchCommandCandidate};

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DispatchSessionInfo {
    pub dispatcher_view: DispatcherView,
    pub available_commands: Vec<DispatchCommandCandidate>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DispatcherView {
    NotInitialized,
    #[serde(rename_all = "camelCase")]
    BeforeDeparture {
        schedule: ScheduleView,
        next_train_path: TrainPathView,
        following_train_paths: Vec<TrainPathView>,
    },
    #[serde(rename_all = "camelCase")]
    Running {
        schedule: ScheduleView,
        train_path: TrainPathView,
        following_train_paths: Vec<TrainPathView>,
        timeline_element: ActivatedTimelineElementView,
        following_timeline_elements: Vec<TimelineElementView>,
        tasks: Vec<TaskView>,
    },
    #[serde(rename_all = "camelCase")]
    Finished {
        schedule: ScheduleView,
    },
}
impl DispatcherView {
    pub fn schedule_key(&self) -> Option<ScheduleKey> {
        match self {
            DispatcherView::NotInitialized => None,
            DispatcherView::BeforeDeparture { schedule, .. } => Some(schedule.key),
            DispatcherView::Running { schedule, .. } => Some(schedule.key),
            DispatcherView::Finished { schedule } => Some(schedule.key),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleView {
    pub key: ScheduleKey,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathView {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActivatedTimelineElementView {
    #[serde(rename_all = "camelCase")]
    Segment {
        id: TimelineElementId,
        name: String,
        started: DateTime<Utc>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Buffer {
        id: TimelineElementId,
        name: Option<String>,
        started: DateTime<Utc>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
}

impl ActivatedTimelineElementView {
    pub fn id(&self) -> TimelineElementId {
        match self {
            ActivatedTimelineElementView::Segment { id, .. } => *id,
            ActivatedTimelineElementView::Buffer { id, .. } => *id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TimelineElementView {
    #[serde(rename_all = "camelCase")]
    Segment {
        id: TimelineElementId,
        name: String,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Buffer {
        id: TimelineElementId,
        name: Option<String>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
}

impl TimelineElementView {
    pub fn id(&self) -> TimelineElementId {
        match self {
            TimelineElementView::Segment { id, .. } => *id,
            TimelineElementView::Buffer { id, .. } => *id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
    pub status: TaskStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DatabaseInitStatus {
    Initializing,
    Ready,
    Failed { error: ApiError },
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    DispatchSessionInfo::export_all(&conf).expect("TS bindings export failed");
}
