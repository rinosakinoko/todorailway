use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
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
        operation_info: OperationInfo,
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
    pub dispatcher_info: DispatcherInfo,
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
pub enum DispatcherInfo {
    NotInitialized,
    #[serde(rename_all = "camelCase")]
    BeforeDepature {
        schedule: ScheduleInfo,
        next_train_path: TrainPathInfo,
    },
    #[serde(rename_all = "camelCase")]
    Stopping {
        schedule: ScheduleInfo,
        train_path: TrainPathInfo,
    },
    #[serde(rename_all = "camelCase")]
    Running {
        schedule: ScheduleInfo,
        train_path: TrainPathInfo,
        timeline_element: TimelineElementInfo,
        next_timeline_element: Option<NextTimelineElementInfo>,
        tasks: Vec<TaskInfo>,
    },
    #[serde(rename_all = "camelCase")]
    Finished {
        schedule: ScheduleInfo,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleInfo {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathInfo {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TimelineElementInfo {
    #[serde(rename_all = "camelCase")]
    Segment {
        id: Uuid,
        name: String,
        start: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Buffer {
        id: Uuid,
        name: Option<String>,
        start: DateTime<Utc>,
    },
}

impl TimelineElementInfo {
    pub fn id(&self) -> Uuid {
        match self {
            TimelineElementInfo::Segment { id, .. } => *id,
            TimelineElementInfo::Buffer { id, .. } => *id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum NextTimelineElementInfo {
    #[serde(rename_all = "camelCase")]
    Segment { id: Uuid, name: String },
    #[serde(rename_all = "camelCase")]
    Buffer { id: Uuid, name: Option<String> },
}

impl NextTimelineElementInfo {
    pub fn id(&self) -> Uuid {
        match self {
            NextTimelineElementInfo::Segment { id, .. } => *id,
            NextTimelineElementInfo::Buffer { id, .. } => *id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TaskInfo {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<Uuid>,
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
