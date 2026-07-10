use std::vec;

use chrono::{DateTime, Utc};

use todorailway_types::{
    ScheduleKey, TaskId, TaskStatus, TimelineElementId, TrainPathId, TrainType,
};

use crate::{
    dispatch_session::{
        dto::{CoreActualData, CoreDispatcherSnapshot},
        error::InvariantViolatedError,
        inspector::{
            calc_timeline_element_start_time, find_following_timeline_elements_after_id,
            find_following_train_paths_after_id, find_timeline_element_from_id_in_schedule,
            find_train_path_from_id,
        },
        CoreDispatchError,
    },
    models::{Schedule, Task, TimelineElement, TrainPath},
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
            CoreDispatcherSnapshot::BeforeDeparture { next_path_id, .. } => {
                let next_train_path = find_train_path_from_id(schedule, *next_path_id).ok_or(
                    InvariantViolatedError::TrainPathRefBroken {
                        path_id: *next_path_id,
                    },
                )?;

                Ok(Self::BeforeDeparture {
                    schedule: CoreSchedueleView::from(schedule),
                    next_train_path: CoreTrainPathView::from(next_train_path),
                    following_train_paths: following_train_path_views(
                        schedule,
                        *next_train_path.id(),
                    )?,
                })
            }
            CoreDispatcherSnapshot::SegmentRunning {
                path_id,
                elem_id,
                started_at,
                ..
            } => running_view(schedule, *path_id, *elem_id, *started_at, None, actual),
            CoreDispatcherSnapshot::BufferRunning {
                path_id,
                elem_id,
                segment_started_at,
                started_at,
                ..
            } => running_view(
                schedule,
                *path_id,
                *elem_id,
                *segment_started_at,
                Some(*started_at),
                actual,
            ),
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
fn running_view(
    schedule: &Schedule,
    path_id: TrainPathId,
    elem_id: TimelineElementId,
    segment_started_at: DateTime<Utc>,
    buffer_started_at: Option<DateTime<Utc>>,
    actual: &CoreActualData,
) -> Result<CoreDispatcherView, CoreDispatchError> {
    let train_path = find_train_path_from_id(schedule, path_id)
        .ok_or(InvariantViolatedError::TrainPathRefBroken { path_id })?;

    let timeline_element = find_timeline_element_from_id_in_schedule(schedule, elem_id).ok_or(
        InvariantViolatedError::TimelineElementRefBroken {
            element_id: elem_id,
        },
    )?;

    Ok(CoreDispatcherView::Running {
        schedule: CoreSchedueleView::from(schedule),
        train_path: CoreTrainPathView::from(train_path),
        following_train_paths: following_train_path_views(schedule, *train_path.id())?,
        timeline_element: CoreActivatedTimelineElementView::from(
            timeline_element,
            calc_timeline_element_start_time(train_path, elem_id)?,
            segment_started_at,
            buffer_started_at,
        ),
        following_timeline_elements: following_timeline_element_views(train_path, elem_id)?,
        tasks: schedule
            .tasks()
            .map(|t| CoreTaskView::from(t, actual))
            .collect(),
    })
}
fn following_train_path_views(
    schedule: &Schedule,
    path_id: TrainPathId,
) -> Result<Vec<CoreTrainPathView>, InvariantViolatedError> {
    Ok(find_following_train_paths_after_id(schedule, path_id)
        .map_err(|_| InvariantViolatedError::TrainPathRefBroken { path_id })?
        .map(CoreTrainPathView::from)
        .collect())
}
fn following_timeline_element_views(
    train_path: &TrainPath,
    elem_id: TimelineElementId,
) -> Result<Vec<CoreTimelineElementView>, InvariantViolatedError> {
    let elems = find_following_timeline_elements_after_id(train_path, elem_id).map_err(|_| {
        InvariantViolatedError::TimelineElementRefBroken {
            element_id: elem_id,
        }
    })?;

    let mut views = vec![];
    for e in elems {
        views.push(CoreTimelineElementView::from(
            e,
            calc_timeline_element_start_time(train_path, *e.id()).map_err(|_| {
                InvariantViolatedError::TimelineElementRefBroken {
                    element_id: elem_id,
                }
            })?,
        ));
    }
    Ok(views)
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

impl From<&TrainPath> for CoreTrainPathView {
    fn from(path: &TrainPath) -> Self {
        Self {
            id: *path.id(),
            name: path.name().into(),
            train_type: path.train_type().clone(),
            start: path.cached_start_time(),
            end: path.cached_start_time() + path.cached_duration().as_time_delta(),
        }
    }
}
/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct CoreActivatedTimelineElementView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment_start: DateTime<Utc>,
    pub segment_started: DateTime<Utc>,
    pub buffer_start: DateTime<Utc>,
    pub buffer_started: Option<DateTime<Utc>>,
    pub end: DateTime<Utc>,
}
impl CoreActivatedTimelineElementView {
    fn from(
        elem: &TimelineElement,
        start_time: DateTime<Utc>,
        segment_started: DateTime<Utc>,
        buffer_started: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id: *elem.id(),
            name: elem.name().to_string(),
            note: elem.note().map(|n| n.to_string()),
            segment_start: start_time,
            segment_started,
            buffer_start: start_time + elem.segment().as_time_delta(),
            buffer_started,
            end: start_time + elem.segment().as_time_delta() + elem.buffer().as_time_delta(),
        }
    }
}

/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct CoreTimelineElementView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment_start: DateTime<Utc>,
    pub buffer_start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
impl CoreTimelineElementView {
    fn from(elem: &TimelineElement, start_time: DateTime<Utc>) -> Self {
        Self {
            id: *elem.id(),
            name: elem.name().to_string(),
            note: elem.note().map(|n| n.to_string()),
            segment_start: start_time,
            buffer_start: start_time + elem.segment().as_time_delta(),
            end: start_time + elem.segment().as_time_delta() + elem.buffer().as_time_delta(),
        }
    }
}

/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct CoreTaskView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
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
            element_id: task.element_id(),
            status,
        }
    }
}
