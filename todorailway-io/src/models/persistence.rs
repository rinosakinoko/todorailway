use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

use crate::models::io_schedule::IoSchedule;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PersistenceRequest {
    pub schedule_key: ScheduleKey,
    pub ops: Vec<PersistOp>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PersistOp {
    InsertDispatcherSnapshot(DispatcherSnapshot),
    UpsertTimelineElementActual {
        element_id: TimelineElementId,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    UpsertTaskCompletion {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
    Full {
        snapshot: DispatcherSnapshot,
        actual: ActualData,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DispatcherSnapshot {
    pub schedule_key: ScheduleKey,
    pub state: DispatcherState,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DispatcherState {
    BeforeDeparture {
        prev_path_id: Option<TrainPathId>,
    },
    Running {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        elem_start: DateTime<Utc>,
    },
    Finished,
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RestoreTriplet {
    pub schedule: IoSchedule,
    pub snapshot: DispatcherSnapshot,
    pub actual: ActualData,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ActualData {
    pub schedule_key: ScheduleKey,
    pub timeline_elements: HashMap<TimelineElementId, TimeRange>,
    pub tasks_completed_at: HashMap<TaskId, DateTime<Utc>>,
}

impl ActualData {
    pub fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            timeline_elements: HashMap::new(),
            tasks_completed_at: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
