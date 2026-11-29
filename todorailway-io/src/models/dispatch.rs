// 保存用に使う

use std::str::FromStr;

use crate::{IoError, IoErrorKind, IoOp, IoOpTarget};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ScheduleExecutionPersistMetaData {
    pub execution_id: String,
    pub schedule_id: String,
    pub schedule_version: u64,
    pub operation: DispatchPersistOp,
    pub state: ExecutionState,
    pub started_at_unix_ms: i64,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DispatchPersistOp {
    UpsertEvents,
    OverwriteAllEvents,
}

// こっちは復元用に使う
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ScheduleExecutionRestoreMetaData {
    pub execution_id: String,
    pub schedule_id: String,
    pub schedule_version: u64,
    pub state: ExecutionState,
    pub started_at_unix_ms: i64,
    pub finished_at_unix_ms: Option<i64>,
}

#[derive(Debug, Clone, Eq, PartialEq, Copy)]
pub enum ExecutionState {
    Running,
    Paused,
    Completed,
    Cancelled,
}
const EXECUTION_STATE_RUNNING: &str = "running";
const EXECUTION_STATE_PAUSED: &str = "paused";
const EXECUTION_STATE_COMPLETED: &str = "completed";
const EXECUTION_STATE_CANCELLED: &str = "canceled";
impl ExecutionState {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExecutionState::Running => EXECUTION_STATE_RUNNING,
            ExecutionState::Paused => EXECUTION_STATE_PAUSED,
            ExecutionState::Completed => EXECUTION_STATE_COMPLETED,
            ExecutionState::Cancelled => EXECUTION_STATE_CANCELLED,
        }
    }
}
impl FromStr for ExecutionState {
    type Err = IoError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            EXECUTION_STATE_RUNNING => Ok(ExecutionState::Running),
            EXECUTION_STATE_PAUSED => Ok(ExecutionState::Paused),
            EXECUTION_STATE_COMPLETED => Ok(ExecutionState::Completed),
            EXECUTION_STATE_CANCELLED => Ok(ExecutionState::Cancelled),
            _ => Err(IoErrorKind::BrokenDataDetected {
                source: None,
                details: Some(format!("Invalid execution state string: {}", s)),
            }
            .into_error(IoOp::Load(IoOpTarget::Execution))),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutionEvent {
    pub event_id: String,
    pub occurred_at_unix_ms: i64,
    pub event_type: ExecutionEventType,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ExecutionEventType {
    SegmentStart {
        train_path_id: String,
        timeline_element_id: String,
    },
    BufferStart {
        train_path_id: String,
        timeline_element_id: String,
    },
    TimelineElementComplete {
        train_path_id: String,
        timeline_element_id: String,
    },
    TaskComplete {
        train_path_id: String,
        timeline_element_id: String,
        task_id: String,
    },
    Pause,
    Resume,
    Cancel,
}
const EXECUTION_EVENT_TYPE_SEGMENT_START: &str = "segment_start";
const EXECUTION_EVENT_TYPE_BUFFER_START: &str = "buffer_start";
const EXECUTION_EVENT_TYPE_TIMELINE_ELEMENT_COMPLETE: &str = "timeline_element_complete";
const EXECUTION_EVENT_TYPE_TASK_COMPLETE: &str = "task_complete";
const EXECUTION_EVENT_TYPE_PAUSE: &str = "pause";
const EXECUTION_EVENT_TYPE_RESUME: &str = "resume";
const EXECUTION_EVENT_TYPE_CANCEL: &str = "cancel";
impl ExecutionEventType {
    pub fn from_row(
        event_type_str: &str,
        train_path_id: Option<String>,
        timeline_element_id: Option<String>,
        task_id: Option<String>,
    ) -> Option<Self> {
        match event_type_str {
            EXECUTION_EVENT_TYPE_SEGMENT_START => Some(ExecutionEventType::SegmentStart {
                train_path_id: train_path_id?,
                timeline_element_id: timeline_element_id?,
            }),
            EXECUTION_EVENT_TYPE_BUFFER_START => Some(ExecutionEventType::BufferStart {
                train_path_id: train_path_id?,
                timeline_element_id: timeline_element_id?,
            }),
            EXECUTION_EVENT_TYPE_TIMELINE_ELEMENT_COMPLETE => {
                Some(ExecutionEventType::TimelineElementComplete {
                    train_path_id: train_path_id?,
                    timeline_element_id: timeline_element_id?,
                })
            }
            EXECUTION_EVENT_TYPE_TASK_COMPLETE => Some(ExecutionEventType::TaskComplete {
                train_path_id: train_path_id?,
                timeline_element_id: timeline_element_id?,
                task_id: task_id?,
            }),
            EXECUTION_EVENT_TYPE_PAUSE => Some(ExecutionEventType::Pause),
            EXECUTION_EVENT_TYPE_RESUME => Some(ExecutionEventType::Resume),
            EXECUTION_EVENT_TYPE_CANCEL => Some(ExecutionEventType::Cancel),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ExecutionEventType::SegmentStart { .. } => EXECUTION_EVENT_TYPE_SEGMENT_START,
            ExecutionEventType::BufferStart { .. } => EXECUTION_EVENT_TYPE_BUFFER_START,
            ExecutionEventType::TimelineElementComplete { .. } => {
                EXECUTION_EVENT_TYPE_TIMELINE_ELEMENT_COMPLETE
            }
            ExecutionEventType::TaskComplete { .. } => EXECUTION_EVENT_TYPE_TASK_COMPLETE,
            ExecutionEventType::Pause => EXECUTION_EVENT_TYPE_PAUSE,
            ExecutionEventType::Resume => EXECUTION_EVENT_TYPE_RESUME,
            ExecutionEventType::Cancel => EXECUTION_EVENT_TYPE_CANCEL,
        }
    }
}
