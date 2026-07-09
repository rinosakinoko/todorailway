use chrono::{DateTime, Utc};
use nonempty_collections::NonEmptyIterator;
use todorailway_types::{
    ScheduleKey, TaskId, TaskStatus, TimelineElementId, TrainPathId, TrainType,
};

use crate::{
    dispatch_session::{
        dto::{CoreActualData, CoreDispatcherSnapshot},
        error::InvariantViolatedError,
        inspect_schedule::{
            find_following_timeline_elements_after_id, find_following_train_paths_after_id,
            find_next_train_path_based_on_id, find_timeline_element_from_id,
            find_timeline_element_from_id_in_schedule, find_train_path_from_id,
        },
        CoreDispatchError,
    },
    models::{
        validated::{ValidatedTask, ValidatedTimelineElement, ValidatedTrainPath},
        Buffer, Schedule, Segment, Task, TimelineElement,
    },
};

/// App側にもDTOとして露出させる。Dispatcherの状態をUIに表示する際に必要となりそうな情報をまとめておく。
#[derive(Debug, Clone)]
pub enum CoreDispatcherView {
    BeforeDeparture {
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
    /// - BeforeDepartureなのにNextPathがない状態では`DispatcherError::InvariantViolated`
    /// - dispatcherInternalStatusがscheduleにないpathやelemのidを保持していた場合、`ScheduleError::TrainPathRefBroken`や`ScheduleError::TimelineElementRefBroken`
    pub(crate) fn from(
        snapshot: &CoreDispatcherSnapshot,
        schedule: &Schedule,
        actual: &CoreActualData,
    ) -> Result<Self, CoreDispatchError> {
        match snapshot {
            CoreDispatcherSnapshot::BeforeDeparture {
                prev_path_id: Some(prev_path_id),
                ..
            } => {
                let Some(next_train_path) =
                    find_next_train_path_based_on_id(schedule, *prev_path_id).map_err(|_| {
                        InvariantViolatedError::TrainPathRefBroken {
                            path_id: *prev_path_id,
                        }
                    })?
                else {
                    return Err(InvariantViolatedError::InvalidDispatcherState {
                        details: "next pathがないにもかかわらず、Finishedに遷移できていません。"
                            .to_string(),
                    }
                    .into());
                };

                Ok(Self::BeforeDeparture {
                    schedule: CoreSchedueleView::from(schedule),
                    next_train_path: CoreTrainPathView::from(next_train_path),
                    following_train_paths: find_following_train_paths_after_id(
                        schedule,
                        *next_train_path.id(),
                    )
                    .map_err(|_| InvariantViolatedError::TrainPathRefBroken {
                        path_id: *next_train_path.id(),
                    })?
                    .map(CoreTrainPathView::from)
                    .collect(),
                })
            }
            CoreDispatcherSnapshot::BeforeDeparture {
                prev_path_id: None, ..
            } => {
                let next_train_path = schedule.train_paths().next().0;

                Ok(Self::BeforeDeparture {
                    schedule: CoreSchedueleView::from(schedule),
                    next_train_path: CoreTrainPathView::from(next_train_path),
                    following_train_paths: find_following_train_paths_after_id(
                        schedule,
                        *next_train_path.id(),
                    )
                    .map_err(|_| InvariantViolatedError::TrainPathRefBroken {
                        path_id: *next_train_path.id(),
                    })?
                    .map(CoreTrainPathView::from)
                    .collect(),
                })
            }
            CoreDispatcherSnapshot::Running {
                path_id,
                elem_id,
                elem_start,
                ..
            } => {
                let Some(train_path) = find_train_path_from_id(schedule, *path_id) else {
                    return Err(
                        InvariantViolatedError::TrainPathRefBroken { path_id: *path_id }.into(),
                    );
                };

                let Some(timeline_element) =
                    find_timeline_element_from_id_in_schedule(schedule, *elem_id)
                else {
                    return Err(InvariantViolatedError::TimelineElementRefBroken {
                        element_id: *elem_id,
                    }
                    .into());
                };

                Ok(Self::Running {
                    schedule: CoreSchedueleView::from(schedule),
                    train_path: CoreTrainPathView::from(train_path),
                    following_train_paths: find_following_train_paths_after_id(
                        schedule,
                        *train_path.id(),
                    )
                    .map_err(|_| InvariantViolatedError::TrainPathRefBroken {
                        path_id: *train_path.id(),
                    })?
                    .map(CoreTrainPathView::from)
                    .collect(),
                    timeline_element: CoreActivatedTimelineElementView::from(
                        timeline_element,
                        *elem_start,
                    ),
                    following_timeline_elements: find_following_timeline_elements_after_id(
                        train_path, *elem_id,
                    )
                    .map_err(|_| InvariantViolatedError::TimelineElementRefBroken {
                        element_id: *elem_id,
                    })?
                    .map(CoreTimelineElementView::from)
                    .collect(),
                    tasks: schedule
                        .tasks()
                        .map(|t| CoreTaskView::from(t, actual))
                        .collect(),
                })
            }
            CoreDispatcherSnapshot::Finished { .. } => Ok(Self::Finished {
                schedule: CoreSchedueleView::from(schedule),
            }),
        }
    }

    pub fn schedule(&self) -> &CoreSchedueleView {
        match self {
            CoreDispatcherView::BeforeDeparture { schedule, .. } => schedule,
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
impl From<&Schedule> for CoreSchedueleView {
    fn from(validated: &Schedule) -> Self {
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
pub struct CoreTimelineElementView(pub CoreSegmentView, pub CoreBufferView);

#[derive(Debug, Clone)]
pub struct CoreSegmentView {
    pub id: TimelineElementId,
    pub name: String,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
#[derive(Debug, Clone)]
pub struct CoreBufferView {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl From<&TimelineElement> for CoreTimelineElementView {
    fn from(elem: &TimelineElement) -> Self {
        Self(elem.segment().into(), elem.buffer().into())
    }
}
impl From<&Segment> for CoreSegmentView {
    fn from(value: &Segment) -> Self {
        Self {
            id: *value.id(),
            name: value.name().into(),
            start: value.time_range().start(),
            end: value.time_range().end(),
        }
    }
}
impl From<&Buffer> for CoreBufferView {
    fn from(value: &Buffer) -> Self {
        Self {
            id: *value.id(),
            name: value.name().map(Into::into),
            start: value.time_range().start(),
            end: value.time_range().end(),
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
    fn from(task: &Task, actual: &CoreActualData) -> Self {
        let status = actual
            .tasks_completed_at()
            .find(|t| t.0 == task.id())
            .map(|t| TaskStatus::Completed { completed_at: *t.1 })
            .unwrap_or(TaskStatus::Pending);

        Self {
            id: *task.id(),
            title: task.title().into(),
            note: task.note().map(Into::into),
            segment_id: task.segment_id().clone(),
            status,
        }
    }
}
