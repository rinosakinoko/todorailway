use chrono::{DateTime, Utc};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum CoreDispatcherInfo {
    BeforeDepature {
        schedule: CoreSchedueleInfo,
        next_train_path: CoreTrainPathInfo,
        following_train_paths: Vec<CoreTrainPathInfo>,
    },
    Running {
        schedule: CoreSchedueleInfo,
        train_path: CoreTrainPathInfo,
        following_train_paths: Vec<CoreTrainPathInfo>,
        timeline_element: CoreActivatedTimelineElementInfo,
        following_timeline_elements: Vec<CoreTimelineElementInfo>,
        tasks: Vec<CoreTaskInfo>,
    },
    Finished {
        schedule: CoreSchedueleInfo,
    },
}

impl CoreDispatcherInfo {
    pub fn schedule(&self) -> &CoreSchedueleInfo {
        match self {
            CoreDispatcherInfo::BeforeDepature { schedule, .. } => schedule,
            CoreDispatcherInfo::Running { schedule, .. } => schedule,
            CoreDispatcherInfo::Finished { schedule } => schedule,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoreSchedueleInfo {
    pub id: Uuid,
    pub name: String,
}
#[derive(Debug, Clone)]
pub struct CoreTrainPathInfo {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub enum CoreActivatedTimelineElementInfo {
    Segment {
        id: Uuid,
        name: String,
        started: DateTime<Utc>,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
    Buffer {
        id: Uuid,
        name: Option<String>,
        started: DateTime<Utc>,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
}
impl CoreActivatedTimelineElementInfo {
    pub(crate) fn id(&self) -> Uuid {
        match self {
            CoreActivatedTimelineElementInfo::Segment { id, .. } => *id,
            CoreActivatedTimelineElementInfo::Buffer { id, .. } => *id,
        }
    }

    pub(crate) fn start(&self) -> DateTime<Utc> {
        match self {
            CoreActivatedTimelineElementInfo::Segment { started, .. } => *started,
            CoreActivatedTimelineElementInfo::Buffer { started, .. } => *started,
        }
    }
}
#[derive(Debug, Clone)]
pub enum CoreTimelineElementInfo {
    Segment {
        id: Uuid,
        name: String,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
    Buffer {
        id: Uuid,
        name: Option<String>,
        planned_start: DateTime<Utc>,
        planned_end: DateTime<Utc>,
    },
}

#[derive(Debug, Clone)]
pub struct CoreTaskInfo {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<Uuid>,
    pub status: TaskStatus,
}
