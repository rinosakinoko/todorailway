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
            ActualDataKind::TimelineElement(e) => match e.status {
                ActualTimelineElementStatus::SegmentRunning { segment_started_at } => write!(
                    f,
                    "(id: {}))SegmentRunning: segment_started_at={}",
                    e.element_id, segment_started_at
                ),
                ActualTimelineElementStatus::BufferRunning {
                    segment_started_at,
                    buffer_started_at,
                } => write!(
                    f,
                    "(id: {}))BufferRunning: segment_started_at={}, buffer_started_at={}",
                    e.element_id, segment_started_at, buffer_started_at
                ),
                ActualTimelineElementStatus::Finished {
                    segment_started_at,
                    buffer_started_at,
                    ended_at,
                } => write!(
                    f,
                    "(id: {}))Finished: segment_started_at={}, buffer_started_at={}, ended_at={}",
                    e.element_id, segment_started_at, buffer_started_at, ended_at
                ),
            },
            ActualDataKind::TaskCompletion(t) => write!(
                f,
                "(id: {}))TaskCompletion: completed_at={}",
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
    pub element_id: String,
    pub status: ActualTimelineElementStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ActualTimelineElementStatus {
    SegmentRunning {
        segment_started_at: i64,
    },
    BufferRunning {
        segment_started_at: i64,
        buffer_started_at: i64,
    },
    Finished {
        segment_started_at: i64,
        buffer_started_at: i64,
        ended_at: i64,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActualTaskCompletion {
    pub task_id: String,
    pub completed_at: i64,
}
