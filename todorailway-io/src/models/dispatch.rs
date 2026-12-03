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
    pub finished_at_unix_ms: Option<i64>,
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
    Finish,
    Cancel,
}
const EXECUTION_EVENT_TYPE_SEGMENT_START: &str = "segment_start";
const EXECUTION_EVENT_TYPE_BUFFER_START: &str = "buffer_start";
const EXECUTION_EVENT_TYPE_TIMELINE_ELEMENT_COMPLETE: &str = "timeline_element_complete";
const EXECUTION_EVENT_TYPE_TASK_COMPLETE: &str = "task_complete";
const EXECUTION_EVENT_TYPE_PAUSE: &str = "pause";
const EXECUTION_EVENT_TYPE_RESUME: &str = "resume";
const EXECUTION_EVENT_TYPE_CANCEL: &str = "cancel";
const EXECUTION_EVENT_TYPE_FINISH: &str = "finish";
impl ExecutionEventType {
    pub fn try_from_row(
        event_type_str: &str,
        train_path_id: Option<String>,
        timeline_element_id: Option<String>,
        task_id: Option<String>,
    ) -> Result<Self, IoError> {
        let op = IoOp::Load(IoOpTarget::Execution);
        match event_type_str {
            EXECUTION_EVENT_TYPE_SEGMENT_START => Ok(ExecutionEventType::SegmentStart {
                train_path_id: train_path_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing train_path_id for segment start event".into()),
                    }
                    .into_error(op)
                })?,
                timeline_element_id: timeline_element_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing timeline_element_id for segment start event".into()),
                    }
                    .into_error(op)
                })?,
            }),
            EXECUTION_EVENT_TYPE_BUFFER_START => Ok(ExecutionEventType::BufferStart {
                train_path_id: train_path_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing train_path_id for buffer start event".into()),
                    }
                    .into_error(op)
                })?,
                timeline_element_id: timeline_element_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing timeline_element_id for buffer start event".into()),
                    }
                    .into_error(op)
                })?,
            }),
            EXECUTION_EVENT_TYPE_TIMELINE_ELEMENT_COMPLETE => {
                Ok(ExecutionEventType::TimelineElementComplete {
                    train_path_id: train_path_id.ok_or_else(|| {
                        IoErrorKind::BrokenDataDetected {
                            source: None,
                            details: Some(
                                "Missing train_path_id for timeline element complete event".into(),
                            ),
                        }
                        .into_error(op)
                    })?,
                    timeline_element_id: timeline_element_id.ok_or_else(|| {
                        IoErrorKind::BrokenDataDetected {
                            source: None,
                            details: Some(
                                "Missing timeline_element_id for timeline element complete event"
                                    .into(),
                            ),
                        }
                        .into_error(op)
                    })?,
                })
            }
            EXECUTION_EVENT_TYPE_TASK_COMPLETE => Ok(ExecutionEventType::TaskComplete {
                train_path_id: train_path_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing train_path_id for task complete event".into()),
                    }
                    .into_error(op)
                })?,
                timeline_element_id: timeline_element_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing timeline_element_id for task complete event".into()),
                    }
                    .into_error(op)
                })?,
                task_id: task_id.ok_or_else(|| {
                    IoErrorKind::BrokenDataDetected {
                        source: None,
                        details: Some("Missing task_id for task complete event".into()),
                    }
                    .into_error(op)
                })?,
            }),
            EXECUTION_EVENT_TYPE_FINISH => Ok(ExecutionEventType::Finish),
            EXECUTION_EVENT_TYPE_PAUSE => Ok(ExecutionEventType::Pause),
            EXECUTION_EVENT_TYPE_RESUME => Ok(ExecutionEventType::Resume),
            EXECUTION_EVENT_TYPE_CANCEL => Ok(ExecutionEventType::Cancel),
            _ => Err(IoErrorKind::BrokenDataDetected {
                source: None,
                details: Some(format!("Unknown execution event type: {}", event_type_str)),
            }
            .into_error(op)),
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
            ExecutionEventType::Finish => EXECUTION_EVENT_TYPE_FINISH,
        }
    }
}
