use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TaskStatus, TrainType};
use ts_rs::TS;
use uuid::Uuid;

use crate::{ApiError, spec::ActionCommandSpec};

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ActionExecutionStatus {
    #[serde(rename_all = "camelCase")]
    Pending { job_id: Uuid },
    #[serde(rename_all = "camelCase")]
    // Boxはenumのバリアント同士のサイズ差を吸収するため
    Ready { operation_info: Box<OperationInfo> },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum PendingTaskCompletionStatus {
    #[serde(rename_all = "camelCase")]
    NotFound { job_id: Uuid },
    #[serde(rename_all = "camelCase")]
    Pending { job_id: Uuid },
    #[serde(rename_all = "camelCase")]
    Ready {
        job_id: Uuid,
        operation_info: Box<OperationInfo>,
    },
    #[serde(rename_all = "camelCase")]
    Failed { job_id: Uuid, error: ApiError },
}

impl PendingTaskCompletionStatus {
    pub fn job_id(&self) -> Uuid {
        match self {
            PendingTaskCompletionStatus::NotFound { job_id } => *job_id,
            PendingTaskCompletionStatus::Pending { job_id, .. } => *job_id,
            PendingTaskCompletionStatus::Ready { job_id, .. } => *job_id,
            PendingTaskCompletionStatus::Failed { job_id, .. } => *job_id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct OperationInfo {
    pub dispatcher_view: DispatcherView,
    pub available_actions: Vec<ActionCommandSpec>,
}

impl OperationInfo {
    pub fn into_ready(self) -> ActionExecutionStatus {
        ActionExecutionStatus::Ready {
            operation_info: Box::new(self),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DispatcherView {
    NotInitialized,
    #[serde(rename_all = "camelCase")]
    BeforeDepature {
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
    pub fn schedule_id(&self) -> Option<Uuid> {
        match self {
            DispatcherView::NotInitialized => None,
            DispatcherView::BeforeDepature { schedule, .. } => Some(schedule.id),
            DispatcherView::Running { schedule, .. } => Some(schedule.id),
            DispatcherView::Finished { schedule, .. } => Some(schedule.id),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleView {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathView {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActivatedTimelineElementView {
    #[serde(rename_all = "camelCase")]
    Segment {
        id: Uuid,
        name: String,
        started: DateTime<Utc>,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Buffer {
        id: Uuid,
        name: Option<String>,
        started: DateTime<Utc>,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
}

impl ActivatedTimelineElementView {
    pub fn id(&self) -> Uuid {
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
        id: Uuid,
        name: String,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Buffer {
        id: Uuid,
        name: Option<String>,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
}

impl TimelineElementView {
    pub fn id(&self) -> Uuid {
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
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<Uuid>,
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
    OperationInfo::export_all(&conf).expect("TS bindings export failed");
}
