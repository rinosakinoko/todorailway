use chrono::{DateTime, Utc};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum CoreDispatcherView {
    BeforeDepature {
        schedule: CoreSchedueleView,
        next_train_path: CoreTrainPathView,
        following_train_paths: Vec<CoreTrainPathView>,
    },
    Running {
        schedule: CoreSchedueleView,
        train_path: CoreTrainPathView,
        following_train_paths: Vec<CoreTrainPathView>,
        timeline_element: CoreActivatedTimelineElementView,
        following_timeline_elements: Vec<CoreTimelineElementView>,
        tasks: Vec<CoreTaskView>,
    },
    Finished {
        schedule: CoreSchedueleView,
    },
}

impl CoreDispatcherView {
    pub fn schedule(&self) -> &CoreSchedueleView {
        match self {
            CoreDispatcherView::BeforeDepature { schedule, .. } => schedule,
            CoreDispatcherView::Running { schedule, .. } => schedule,
            CoreDispatcherView::Finished { schedule } => schedule,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoreSchedueleView {
    pub id: Uuid,
    pub name: String,
}
#[derive(Debug, Clone)]
pub struct CoreTrainPathView {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub enum CoreActivatedTimelineElementView {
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
impl CoreActivatedTimelineElementView {
    pub(crate) fn id(&self) -> Uuid {
        match self {
            CoreActivatedTimelineElementView::Segment { id, .. } => *id,
            CoreActivatedTimelineElementView::Buffer { id, .. } => *id,
        }
    }

    pub(crate) fn start(&self) -> DateTime<Utc> {
        match self {
            CoreActivatedTimelineElementView::Segment { started, .. } => *started,
            CoreActivatedTimelineElementView::Buffer { started, .. } => *started,
        }
    }
}
#[derive(Debug, Clone)]
pub enum CoreTimelineElementView {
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
pub struct CoreTaskView {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<Uuid>,
    pub status: TaskStatus,
}
