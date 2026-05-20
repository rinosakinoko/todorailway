use std::collections::HashMap;

use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

use crate::models::io_schedule::IoSchedule;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PersistenceRequest {
    pub schedule_key: ScheduleKey,
    pub ops: Vec<PersistOp>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PersistOp {
    UpsertDispatcherSnapshot(DispatcherSnapshot),
    UpsertTimelineElementActual {
        element_id: TimelineElementId,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    UpsertTaskCompletion {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
    DeleteTaskCompletion {
        task_id: TaskId,
    }, // MVP外
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DispatcherSnapshot {
    BeforeDeparture {
        schedule_key: ScheduleKey,
        prev_path_id: Option<TrainPathId>,
    },
    Running {
        schedule_key: ScheduleKey,
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        elem_start: DateTime<Utc>,
    },
    Finished {
        schedule_key: ScheduleKey,
    },
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RestoreTriplet {
    pub schedule: IoSchedule,
    pub dispatcher_snapshot: DispatcherSnapshot,
    pub actual_data: ActualData,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ActualData {
    pub schedule_key: ScheduleKey,
    pub timeline_elements: HashMap<TimelineElementId, TimeRange>,
    pub tasks_completed_at: HashMap<TaskId, DateTime<Utc>>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
