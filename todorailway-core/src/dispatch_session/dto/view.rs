use chrono::{DateTime, Utc};
use todorailway_types::{TaskStatus, TrainType};

use crate::{
    dispatch_session::dto::{actual::ActualData, dispatcher_snapshot::DispatcherStatusSnapshot},
    error::{DispatcherError, ScheduleError},
    models::{
        id::{ScheduleKey, TaskId, TimelineElementId, TrainPathId},
        validated::{
            ValidatedSchedule, ValidatedTask, ValidatedTimelineElement, ValidatedTrainPath,
        },
    },
    CoreError,
};

/// App側にもDTOとして露出させる。Dispatcherの状態をUIに表示する際に必要となりそうな情報をまとめておく。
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
    pub(crate) fn from(
        snapshot: &DispatcherStatusSnapshot,
        schedule: &ValidatedSchedule,
        actual: &ActualData,
    ) -> Result<Self, CoreError> {
        match snapshot {
            DispatcherStatusSnapshot::BeforeDepature {
                prev_path_id: Some(prev_path_id),
            } => {
                let Some(next_train_path) =
                    schedule.find_next_train_path_based_on_id(*prev_path_id)?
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
            DispatcherStatusSnapshot::BeforeDepature { prev_path_id: None } => {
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
                cur_path_id,
                cur_elem_id,
                cur_elem_start,
                ..
            } => {
                let Some(train_path) = schedule.find_train_path_from_id(*cur_path_id) else {
                    return Err(ScheduleError::TrainPathNotFound {
                        path_id: *cur_path_id,
                    }
                    .into());
                };

                let Some(timeline_element) = train_path.find_timeline_element_from_id(*cur_elem_id)
                else {
                    return Err(ScheduleError::TimelineElementNotFound {
                        element_id: *cur_elem_id,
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
                        *cur_elem_start,
                    ),
                    following_timeline_elements: train_path
                        .find_following_timeline_element_after_id(*cur_elem_id)
                        .map(CoreTimelineElementView::from)
                        .collect(),
                    tasks: schedule
                        .tasks()
                        .map(|t| CoreTaskView::from(t, actual))
                        .collect(),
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

/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct CoreSchedueleView {
    pub key: ScheduleKey,
    pub name: String,
}
impl From<&ValidatedSchedule> for CoreSchedueleView {
    fn from(validated: &ValidatedSchedule) -> Self {
        Self {
            key: *validated.key(),
            name: validated.name().into(),
        }
    }
}
/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct CoreTrainPathView {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl From<&ValidatedTrainPath> for CoreTrainPathView {
    fn from(valdated: &ValidatedTrainPath) -> Self {
        Self {
            id: *valdated.id(),
            name: valdated.name().into(),
            train_type: valdated.train_type().clone(),
            start: valdated.time_range().start(),
            end: valdated.time_range().end(),
        }
    }
}
/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub enum CoreActivatedTimelineElementView {
    Segment {
        id: TimelineElementId,
        name: String,
        started: DateTime<Utc>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    Buffer {
        id: TimelineElementId,
        name: Option<String>,
        started: DateTime<Utc>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
}

impl CoreActivatedTimelineElementView {
    pub fn id(&self) -> TimelineElementId {
        match self {
            CoreActivatedTimelineElementView::Segment { id, .. } => *id,
            CoreActivatedTimelineElementView::Buffer { id, .. } => *id,
        }
    }

    pub fn start(&self) -> DateTime<Utc> {
        match self {
            CoreActivatedTimelineElementView::Segment { started, .. } => *started,
            CoreActivatedTimelineElementView::Buffer { started, .. } => *started,
        }
    }

    pub(crate) fn from(validated: &ValidatedTimelineElement, started: DateTime<Utc>) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => CoreActivatedTimelineElementView::Segment {
                id: *s.id(),
                name: s.name().into(),
                started,
                start: s.time_range().start(),
                end: s.time_range().end(),
            },
            ValidatedTimelineElement::Buffer(b) => CoreActivatedTimelineElementView::Buffer {
                id: *b.id(),
                name: b.name().map(Into::into),
                started,
                start: b.time_range().start(),
                end: b.time_range().end(),
            },
        }
    }
}
/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub enum CoreTimelineElementView {
    Segment {
        id: TimelineElementId,
        name: String,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
    Buffer {
        id: TimelineElementId,
        name: Option<String>,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },
}

impl From<&ValidatedTimelineElement> for CoreTimelineElementView {
    fn from(validated: &ValidatedTimelineElement) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => Self::Segment {
                id: *s.id(),
                name: s.name().into(),
                start: s.time_range().start(),
                end: s.time_range().end(),
            },
            ValidatedTimelineElement::Buffer(b) => Self::Buffer {
                id: *b.id(),
                name: b.name().map(Into::into),
                start: b.time_range().start(),
                end: b.time_range().end(),
            },
        }
    }
}
/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct CoreTaskView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
    pub status: TaskStatus,
}

impl CoreTaskView {
    fn from(validated: &ValidatedTask, actual: &ActualData) -> Self {
        let status = actual
            .tasks_completed_at()
            .find(|t| t.0 == validated.id())
            .map(|t| TaskStatus::Completed { completed_at: *t.1 })
            .unwrap_or(TaskStatus::Pending);

        Self {
            id: *validated.id(),
            title: validated.title().into(),
            note: validated.note().map(Into::into),
            segment_id: validated.segment_id().copied(),
            status,
        }
    }
}
