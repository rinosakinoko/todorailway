use crate::{
    ActualData, ActualTaskCompletion, ActualTimelineElement, DispatchPersistOp,
    DispatchPersistenceRequest, DispatcherSnapshot,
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
    pub start_time: i64,
    pub end_time: i64,
}

impl From<UpsertTimelineElementActualRequest> for DispatchPersistenceRequest {
    fn from(request: UpsertTimelineElementActualRequest) -> Self {
        Self {
            schedule_id: request.schedule_id,
            schedule_version: request.schedule_version,
            ops: vec![DispatchPersistOp::UpsertTimelineElementActual(
                ActualTimelineElement {
                    timeline_element_id: request.timeline_element_id,
                    start_time: request.start_time,
                    end_time: request.end_time,
                },
            )],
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
