use std::fmt::Display;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DispatchPersistenceRequest {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub ops: Vec<DispatchPersistOp>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DispatchPersistOp {
    InsertDispatcherSnapshot(DispatcherSnapshot),
    UpsertTimelineElementActual(ActualTimelineElement),
    UpsertTaskCompletion(ActualTaskCompletion),
    Full {
        snapshot: DispatcherSnapshot,
        actual: ActualData,
    },
}

impl From<DispatcherSnapshot> for DispatchPersistOp {
    fn from(snapshot: DispatcherSnapshot) -> Self {
        Self::InsertDispatcherSnapshot(snapshot)
    }
}

impl From<ActualTimelineElement> for DispatchPersistOp {
    fn from(element: ActualTimelineElement) -> Self {
        Self::UpsertTimelineElementActual(element)
    }
}

impl From<ActualTaskCompletion> for DispatchPersistOp {
    fn from(completion: ActualTaskCompletion) -> Self {
        Self::UpsertTaskCompletion(completion)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DispatcherSnapshot {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub state_json: String,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ActualData {
    pub schedule_id: String,
    pub schedule_version: u64,
    pub actuals: Vec<ActualDataKind>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ActualDataKind {
    TimelineElement(ActualTimelineElement),
    TaskCompletion(ActualTaskCompletion),
}
impl Display for ActualDataKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActualDataKind::TimelineElement(e) => write!(
                f,
                "TimelineElement: id={}, start={}, end={}",
                e.timeline_element_id, e.start_time, e.end_time
            ),
            ActualDataKind::TaskCompletion(t) => write!(
                f,
                "TaskCompletion: task_id={}, completed_at={}",
                t.task_id, t.completed_at
            ),
        }
    }
}

impl From<ActualTimelineElement> for ActualDataKind {
    fn from(element: ActualTimelineElement) -> Self {
        Self::TimelineElement(element)
    }
}

impl From<ActualTaskCompletion> for ActualDataKind {
    fn from(completion: ActualTaskCompletion) -> Self {
        Self::TaskCompletion(completion)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActualTimelineElement {
    pub timeline_element_id: String,
    pub start_time: i64,
    pub end_time: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActualTaskCompletion {
    pub task_id: String,
    pub completed_at: i64,
}
