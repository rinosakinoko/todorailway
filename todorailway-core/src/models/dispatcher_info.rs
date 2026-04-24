use chrono::{DateTime, Utc};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum CoreDispatcherInfo {
    BeforeDepature {
        schedule: CoreSchedueleInfo,
        next_train_path: CoreTrainPathInfo,
    },
    Running {
        schedule: CoreSchedueleInfo,
        train_path: CoreTrainPathInfo,
        timeline_element: CoreTimelineElementInfo,
        next_timeline_element: Option<CoreNextTimelineElementInfo>,
        tasks: Vec<CoreTaskInfo>,
    },
    Finished {
        schedule: CoreSchedueleInfo,
    },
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
}

#[derive(Debug, Clone)]
pub enum CoreTimelineElementInfo {
    Segment {
        id: Uuid,
        name: String,
        start: DateTime<Utc>,
    },
    Buffer {
        id: Uuid,
        name: Option<String>,
        start: DateTime<Utc>,
    },
}
impl CoreTimelineElementInfo {
    pub(crate) fn id(&self) -> Uuid {
        match self {
            CoreTimelineElementInfo::Segment { id, .. } => *id,
            CoreTimelineElementInfo::Buffer { id, .. } => *id,
        }
    }

    pub(crate) fn start(&self) -> DateTime<Utc> {
        match self {
            CoreTimelineElementInfo::Segment { start, .. } => *start,
            CoreTimelineElementInfo::Buffer { start, .. } => *start,
        }
    }
}
#[derive(Debug, Clone)]
pub enum CoreNextTimelineElementInfo {
    Segment { id: Uuid, name: String },
    Buffer { id: Uuid, name: Option<String> },
}

#[derive(Debug, Clone)]
pub struct CoreTaskInfo {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<Uuid>,
    pub status: TaskStatus,
}
