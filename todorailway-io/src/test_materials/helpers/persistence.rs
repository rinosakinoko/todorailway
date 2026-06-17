use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

use crate::{ActualData, DispatcherSnapshot, PersistOp, PersistenceRequest};

pub struct InsertDispatcherSnapshotRequest {
    pub key: ScheduleKey,
    pub snapshot: DispatcherSnapshot,
}

impl From<InsertDispatcherSnapshotRequest> for PersistenceRequest {
    fn from(request: InsertDispatcherSnapshotRequest) -> Self {
        Self {
            schedule_key: request.key,
            ops: vec![PersistOp::InsertDispatcherSnapshot(request.snapshot)],
        }
    }
}

pub struct UpsertTimelineElementActualRequest {
    pub key: ScheduleKey,
    pub element_id: TimelineElementId,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl From<UpsertTimelineElementActualRequest> for PersistenceRequest {
    fn from(request: UpsertTimelineElementActualRequest) -> Self {
        Self {
            schedule_key: request.key,
            ops: vec![PersistOp::UpsertTimelineElementActual {
                element_id: request.element_id,
                start: request.start,
                end: request.end,
            }],
        }
    }
}

pub struct UpsertTaskCompletionRequest {
    pub key: ScheduleKey,
    pub task_id: TaskId,
    pub completed_at: DateTime<Utc>,
}

impl From<UpsertTaskCompletionRequest> for PersistenceRequest {
    fn from(request: UpsertTaskCompletionRequest) -> Self {
        Self {
            schedule_key: request.key,
            ops: vec![PersistOp::UpsertTaskCompletion {
                task_id: request.task_id,
                completed_at: request.completed_at,
            }],
        }
    }
}

pub struct FullPersistenceRequest {
    pub key: ScheduleKey,
    pub snapshot: DispatcherSnapshot,
    pub actual: ActualData,
}

impl From<FullPersistenceRequest> for PersistenceRequest {
    fn from(request: FullPersistenceRequest) -> Self {
        Self {
            schedule_key: request.key,
            ops: vec![PersistOp::Full {
                snapshot: request.snapshot,
                actual: request.actual,
            }],
        }
    }
}
