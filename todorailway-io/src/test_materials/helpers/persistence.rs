use crate::{
    ActualData, ActualTaskCompletion, ActualTimelineElement, ActualTimelineElementStatus,
    DispatchPersistOp, DispatchPersistenceRequest, DispatcherSnapshot,
};

pub struct InsertDispatcherSnapshotRequest {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub snapshot: DispatcherSnapshot,
}

impl From<InsertDispatcherSnapshotRequest> for DispatchPersistenceRequest {
    fn from(request: InsertDispatcherSnapshotRequest) -> Self {
        Self {
            schedule_id: request.schedule_id,
            schedule_version: request.schedule_version,
            ops: vec![DispatchPersistOp::InsertDispatcherSnapshot(
                request.snapshot,
            )],
        }
    }
}

pub struct UpsertTimelineElementActualRequest {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub timeline_element_id: String,
    pub segment_start_time: i64,
    pub buffer_start_time: Option<i64>,
    pub end_time: Option<i64>,
}

impl From<UpsertTimelineElementActualRequest> for DispatchPersistenceRequest {
    fn from(request: UpsertTimelineElementActualRequest) -> Self {
        let elem_status = match (
            request.segment_start_time,
            request.buffer_start_time,
            request.end_time,
        ) {
            (segment_started_at, None, None) => {
                ActualTimelineElementStatus::SegmentRunning { segment_started_at }
            }
            (segment_started_at, Some(buffer_started_at), None) => {
                ActualTimelineElementStatus::BufferRunning {
                    segment_started_at,
                    buffer_started_at,
                }
            }
            (segment_started_at, Some(buffer_started_at), Some(ended_at)) => {
                ActualTimelineElementStatus::Finished {
                    segment_started_at,
                    buffer_started_at,
                    ended_at,
                }
            }
            _ => panic!("Invalid combination of times for UpsertTimelineElementActualRequest"),
        };
        let actual_elem = ActualTimelineElement {
            element_id: request.timeline_element_id,
            status: elem_status,
        };
        Self {
            schedule_id: request.schedule_id,
            schedule_version: request.schedule_version,
            ops: vec![DispatchPersistOp::UpsertTimelineElementActual(actual_elem)],
        }
    }
}

pub struct UpsertTaskCompletionRequest {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub task_id: String,
    pub completed_at: i64,
}

impl From<UpsertTaskCompletionRequest> for DispatchPersistenceRequest {
    fn from(request: UpsertTaskCompletionRequest) -> Self {
        Self {
            schedule_id: request.schedule_id,
            schedule_version: request.schedule_version,
            ops: vec![DispatchPersistOp::UpsertTaskCompletion(
                ActualTaskCompletion {
                    task_id: request.task_id,
                    completed_at: request.completed_at,
                },
            )],
        }
    }
}

pub struct FullPersistenceRequest {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub snapshot: DispatcherSnapshot,
    pub actual: ActualData,
}

impl From<FullPersistenceRequest> for DispatchPersistenceRequest {
    fn from(request: FullPersistenceRequest) -> Self {
        Self {
            schedule_id: request.schedule_id,
            schedule_version: request.schedule_version,
            ops: vec![DispatchPersistOp::Full {
                snapshot: request.snapshot,
                actual: request.actual,
            }],
        }
    }
}
