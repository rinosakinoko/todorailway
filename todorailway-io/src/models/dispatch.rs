// 保存用に使う

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DispatchPersistenceRequest {
    pub execution_id: String,
    pub schedule_id: String,
    pub schedule_version: u64,
    pub events: Vec<ExecutionEvent>,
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
pub struct ScheduleExecution {
    pub execution_id: String,
    pub schedule_id: String,
    pub schedule_version: u64,
    pub events: Vec<ExecutionEvent>,
    pub state: ExecutionState,
    pub started_at_unix_ms: i64,
}

#[derive(Debug, Clone, Eq, PartialEq, Copy)]
pub enum ExecutionState {
    Running,
    Paused,
    Completed { finished_at_unix_ms: i64 },
    Cancelled,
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
