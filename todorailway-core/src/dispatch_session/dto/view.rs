use chrono::{DateTime, Utc};
use todorailway_types::{TaskStatus, TrainType};
use uuid::Uuid;

use crate::{
    dto::dispatcher_snapshot::DispatcherStatusSnapshot,
    error::{DispatcherError, ScheduleError},
    models::validated::{
        ValidatedSchedule, ValidatedTask, ValidatedTimelineElement, ValidatedTrainPath,
    },
    CoreError,
};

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
    ///
    /// ## Errors
    /// - BeforeDepatureなのにNextPathがない状態では`DispatcherError::InvariantViolated`
    /// - dispatcherInternalStatusがscheduleにないpathやelemのidを保持していた場合、`ScheduleError::TrainPathNotFound`や`ScheduleError::TimelineElementNotFound`
    pub fn from(
        snapshot: &DispatcherStatusSnapshot,
        schedule: &ValidatedSchedule,
    ) -> Result<Self, CoreError> {
        match snapshot {
            DispatcherStatusSnapshot::BeforeDepature {
                prev_train_path_id: Some(prev_train_path_id),
            } => {
                let Some(next_train_path) =
                    schedule.find_next_train_path_based_on_id(*prev_train_path_id.as_uuid())?
                else {
                    return Err(DispatcherError::InvariantViolated {
                        details: "next pathがないにもかかわらず、Finishedに遷移できていません。"
                            .to_string(),
                    }
                    .into());
                };

                Ok(Self::BeforeDepature {
                    schedule: CoreSchedueleView::from(schedule),
                    next_train_path: CoreTrainPathView::from(next_train_path),
                    following_train_paths: schedule
                        .find_following_train_path_after_id(*next_train_path.id())
                        .map(CoreTrainPathView::from)
                        .collect(),
                })
            }
            DispatcherStatusSnapshot::BeforeDepature {
                prev_train_path_id: None,
            } => {
                let next_train_path = schedule.find_first_train_path();

                Ok(Self::BeforeDepature {
                    schedule: CoreSchedueleView::from(schedule),
                    next_train_path: CoreTrainPathView::from(next_train_path),
                    following_train_paths: schedule
                        .find_following_train_path_after_id(*next_train_path.id())
                        .map(CoreTrainPathView::from)
                        .collect(),
                })
            }
            DispatcherStatusSnapshot::Running {
                current_train_path_id,
                current_timeline_element_id,
                current_element_start,
                ..
            } => {
                let Some(train_path) =
                    schedule.find_train_path_from_id(*current_train_path_id.as_uuid())
                else {
                    return Err(ScheduleError::TrainPathNotFound {
                        path_id: *current_train_path_id.as_uuid(),
                    }
                    .into());
                };

                let Some(timeline_element) = train_path
                    .find_timeline_element_from_id(*current_timeline_element_id.as_uuid())
                else {
                    return Err(ScheduleError::TimelineElementNotFound {
                        element_id: *current_timeline_element_id.as_uuid(),
                    }
                    .into());
                };

                Ok(Self::Running {
                    schedule: CoreSchedueleView::from(schedule),
                    train_path: CoreTrainPathView::from(train_path),
                    following_train_paths: schedule
                        .find_following_train_path_after_id(*train_path.id())
                        .map(CoreTrainPathView::from)
                        .collect(),
                    timeline_element: CoreActivatedTimelineElementView::from(
                        timeline_element,
                        *current_element_start,
                    ),
                    following_timeline_elements: train_path
                        .find_following_timeline_element_after_id(
                            *current_timeline_element_id.as_uuid(),
                        )
                        .map(CoreTimelineElementView::from)
                        .collect(),
                    tasks: schedule.tasks().map(CoreTaskView::from).collect(),
                })
            }
            DispatcherStatusSnapshot::Finished => Ok(Self::Finished {
                schedule: CoreSchedueleView::from(schedule),
            }),
        }
    }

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
impl From<&ValidatedSchedule> for CoreSchedueleView {
    fn from(validated: &ValidatedSchedule) -> Self {
        Self {
            id: *validated.key().schedule_uuid(),
            name: validated.name().into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoreTrainPathView {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
}

impl From<&ValidatedTrainPath> for CoreTrainPathView {
    fn from(valdated: &ValidatedTrainPath) -> Self {
        Self {
            id: *valdated.id(),
            name: valdated.name().into(),
            train_type: valdated.train_type().clone(),
            planned_start: valdated.planned_time_range().start(),
            planned_end: valdated.planned_time_range().end(),
        }
    }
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

    pub fn from(validated: &ValidatedTimelineElement, started: DateTime<Utc>) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => CoreActivatedTimelineElementView::Segment {
                id: *s.id(),
                name: s.name().into(),
                started,
                planned_start: s.time_manager().planned().start(),
                planned_end: s.time_manager().planned().end(),
            },
            ValidatedTimelineElement::Buffer(b) => CoreActivatedTimelineElementView::Buffer {
                id: *b.id(),
                name: b.name().map(Into::into),
                started,
                planned_start: b.planned_time_range().start(),
                planned_end: b.planned_time_range().end(),
            },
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

impl From<&ValidatedTimelineElement> for CoreTimelineElementView {
    fn from(validated: &ValidatedTimelineElement) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => Self::Segment {
                id: *s.id(),
                name: s.name().into(),
                planned_start: s.time_manager().planned().start(),
                planned_end: s.time_manager().planned().end(),
            },
            ValidatedTimelineElement::Buffer(b) => Self::Buffer {
                id: *b.id(),
                name: b.name().map(Into::into),
                planned_start: b.planned_time_range().start(),
                planned_end: b.planned_time_range().end(),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoreTaskView {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<Uuid>,
    pub status: TaskStatus,
}

impl From<&ValidatedTask> for CoreTaskView {
    fn from(validated: &ValidatedTask) -> Self {
        Self {
            id: *validated.id(),
            title: validated.title().into(),
            note: validated.note().map(Into::into),
            segment_id: validated.segment_id().copied(),
            status: validated.task_status().clone(),
        }
    }
}
