use std::vec;

use chrono::{DateTime, Utc};

use todorailway_types::{
    ScheduleKey, TaskId, TaskStatus, TimelineElementId, TrainPathId, TrainType,
};

use crate::{
    dispatch_session::{
        error::InvariantViolatedError,
        inspector::{
            calc_timeline_element_start_time, find_following_timeline_elements_after_id,
            find_following_train_paths_after_id, find_timeline_element_from_id_in_schedule,
            find_train_path_from_id,
        },
        train_dispatcher::status::DispatcherInternalStatus,
        CoreDispatchError, ExecutionEventType, ScheduleExecution,
    },
    models::{Schedule, Task, TimelineElement, TrainPath},
};

/// App側にもDTOとして露出させる。Dispatcherの状態をUIに表示する際に必要となりそうな情報をまとめておく。
#[derive(Debug, Clone)]
pub enum DispatcherView {
    BeforeDeparture {
        schedule: SchedueleDispatchView,
        next_train_path: TrainPathDispatchView,
        following_train_paths: Vec<TrainPathDispatchView>,
    },
    Running {
        schedule: SchedueleDispatchView,
        train_path: TrainPathDispatchView,
        following_train_paths: Vec<TrainPathDispatchView>,
        timeline_element: ActivatedTimelineElementView,
        following_timeline_elements: Vec<TimelineElementDispatchView>,
        tasks: Vec<TaskDispatchView>,
    },
    Finished {
        schedule: SchedueleDispatchView,
    },
}

impl DispatcherView {
    ///
    /// ## Errors
    /// - BeforeDepartureなのにNextPathがない状態では`DispatcherError::InvariantViolated`
    /// - dispatcherInternalStatusがscheduleにないpathやelemのidを保持していた場合、`ScheduleError::TrainPathRefBroken`や`ScheduleError::TimelineElementRefBroken`
    pub(crate) fn from(
        schedule: &Schedule,
        status: &DispatcherInternalStatus,
        execution: &ScheduleExecution,
    ) -> Result<Self, CoreDispatchError> {
        type S = DispatcherInternalStatus;
        match status {
            S::BeforeDeparture { next_path_id, .. } => {
                let next_train_path = find_train_path_from_id(schedule, *next_path_id).ok_or(
                    InvariantViolatedError::TrainPathRefBroken {
                        path_id: *next_path_id,
                    },
                )?;

                Ok(Self::BeforeDeparture {
                    schedule: SchedueleDispatchView::from(schedule),
                    next_train_path: TrainPathDispatchView::from(next_train_path),
                    following_train_paths: following_train_path_views(
                        schedule,
                        *next_train_path.id(),
                    )?,
                })
            }
            S::SegmentRunning {
                path_id,
                elem_id,
                segment_started_at: started_at,
                ..
            } => running_view(schedule, *path_id, *elem_id, *started_at, None, execution),
            S::BufferRunning {
                path_id,
                elem_id,
                segment_started_at,
                buffer_started_at: started_at,
                ..
            } => running_view(
                schedule,
                *path_id,
                *elem_id,
                *segment_started_at,
                Some(*started_at),
                execution,
            ),
            S::Finished { .. } => Ok(Self::Finished {
                schedule: SchedueleDispatchView::from(schedule),
            }),
        }
    }

    pub fn schedule(&self) -> &SchedueleDispatchView {
        type V = DispatcherView;
        match self {
            V::BeforeDeparture { schedule, .. } => schedule,
            V::Running { schedule, .. } => schedule,
            V::Finished { schedule } => schedule,
        }
    }
}
fn running_view(
    schedule: &Schedule,
    path_id: TrainPathId,
    elem_id: TimelineElementId,
    segment_started_at: DateTime<Utc>,
    buffer_started_at: Option<DateTime<Utc>>,
    execution: &ScheduleExecution,
) -> Result<DispatcherView, CoreDispatchError> {
    let train_path = find_train_path_from_id(schedule, path_id)
        .ok_or(InvariantViolatedError::TrainPathRefBroken { path_id })?;

    let timeline_element = find_timeline_element_from_id_in_schedule(schedule, elem_id).ok_or(
        InvariantViolatedError::TimelineElementRefBroken {
            element_id: elem_id,
        },
    )?;

    Ok(DispatcherView::Running {
        schedule: SchedueleDispatchView::from(schedule),
        train_path: TrainPathDispatchView::from(train_path),
        following_train_paths: following_train_path_views(schedule, *train_path.id())?,
        timeline_element: ActivatedTimelineElementView::from(
            timeline_element,
            calc_timeline_element_start_time(train_path, elem_id)?,
            segment_started_at,
            buffer_started_at,
        ),
        following_timeline_elements: following_timeline_element_views(train_path, elem_id)?,
        tasks: schedule
            .tasks()
            .map(|t| TaskDispatchView::from(t, execution))
            .collect(),
    })
}
fn following_train_path_views(
    schedule: &Schedule,
    path_id: TrainPathId,
) -> Result<Vec<TrainPathDispatchView>, InvariantViolatedError> {
    Ok(find_following_train_paths_after_id(schedule, path_id)
        .map_err(|_| InvariantViolatedError::TrainPathRefBroken { path_id })?
        .map(TrainPathDispatchView::from)
        .collect())
}
fn following_timeline_element_views(
    train_path: &TrainPath,
    elem_id: TimelineElementId,
) -> Result<Vec<TimelineElementDispatchView>, InvariantViolatedError> {
    let elems = find_following_timeline_elements_after_id(train_path, elem_id).map_err(|_| {
        InvariantViolatedError::TimelineElementRefBroken {
            element_id: elem_id,
        }
    })?;

    let mut views = vec![];
    for e in elems {
        views.push(TimelineElementDispatchView::from(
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
pub struct SchedueleDispatchView {
    pub key: ScheduleKey,
    pub name: String,
}
impl From<&Schedule> for SchedueleDispatchView {
    fn from(validated: &Schedule) -> Self {
        Self {
            key: validated.key(),
            name: validated.name().into(),
        }
    }
}
/// App側にもDTOとして露出させる。
#[derive(Debug, Clone)]
pub struct TrainPathDispatchView {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl From<&TrainPath> for TrainPathDispatchView {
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
pub struct ActivatedTimelineElementView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment_start: DateTime<Utc>,
    pub segment_started: DateTime<Utc>,
    pub buffer_start: DateTime<Utc>,
    pub buffer_started: Option<DateTime<Utc>>,
    pub end: DateTime<Utc>,
}
impl ActivatedTimelineElementView {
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
pub struct TimelineElementDispatchView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment_start: DateTime<Utc>,
    pub buffer_start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}
impl TimelineElementDispatchView {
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
pub struct TaskDispatchView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
    pub status: TaskStatus,
}

impl TaskDispatchView {
    fn from(task: &Task, execution: &ScheduleExecution) -> Self {
        let status = execution
            .events()
            .filter_map(|e| match e.event_type() {
                ExecutionEventType::TaskComplete { task_id, .. } if task_id == task.id() => {
                    Some(e.occurred_at())
                }
                _ => None,
            })
            .map(|t| TaskStatus::Completed { completed_at: t })
            .last()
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
