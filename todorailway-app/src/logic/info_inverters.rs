use todorailway_contracts::{
    ActivatedTimelineElementInfo, DispatcherInfo, ScheduleInfo, TaskInfo, TimelineElementInfo,
    TrainPathInfo,
};
use todorailway_core::dispatch_session::dto::{
    CoreActivatedTimelineElementView, CoreDispatcherView, CoreSchedueleView, CoreTaskView,
    CoreTimelineElementView, CoreTrainPathView,
};

use crate::error::AppError;

pub(crate) fn core_dispatcher_view_from_contracts(
    view: DispatcherInfo,
) -> Result<CoreDispatcherView, AppError> {
    match view {
        DispatcherInfo::NotInitialized => Err(AppError::InfoInvertFailed {
            current_state: "NotInitialized".into(),
        }),
        DispatcherInfo::BeforeDepature {
            schedule,
            next_train_path,
            following_train_paths,
        } => Ok(CoreDispatcherView::BeforeDepature {
            schedule: core_schedule_view_from_contracts(schedule),
            next_train_path: core_train_path_view_from_contracts(next_train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_view_from_contracts)
                .collect(),
        }),
        DispatcherInfo::Running {
            schedule,
            train_path,
            following_train_paths,
            timeline_element,
            following_timeline_elements,
            tasks,
        } => Ok(CoreDispatcherView::Running {
            schedule: core_schedule_view_from_contracts(schedule),
            train_path: core_train_path_view_from_contracts(train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_view_from_contracts)
                .collect(),
            timeline_element: core_activated_timeline_element_view_from_contracts(timeline_element),
            following_timeline_elements: following_timeline_elements
                .into_iter()
                .map(core_timeline_element_view_from_contracts)
                .collect(),
            tasks: tasks
                .into_iter()
                .map(core_task_view_from_contracts)
                .collect(),
        }),
        DispatcherInfo::Finished { schedule } => Ok(CoreDispatcherView::Finished {
            schedule: core_schedule_view_from_contracts(schedule),
        }),
    }
}

fn core_schedule_view_from_contracts(view: ScheduleInfo) -> CoreSchedueleView {
    CoreSchedueleView {
        id: view.id,
        name: view.name,
    }
}

fn core_train_path_view_from_contracts(view: TrainPathInfo) -> CoreTrainPathView {
    CoreTrainPathView {
        id: view.id,
        name: view.name,
        train_type: view.train_type,
        planned_start: view.planned_start,
        planned_end: view.planned_end,
    }
}

fn core_activated_timeline_element_view_from_contracts(
    view: ActivatedTimelineElementInfo,
) -> CoreActivatedTimelineElementView {
    match view {
        ActivatedTimelineElementInfo::Segment {
            id,
            name,
            planned_start,
            planned_end,
            started,
        } => CoreActivatedTimelineElementView::Segment {
            id,
            name,
            planned_start,
            planned_end,
            started,
        },
        ActivatedTimelineElementInfo::Buffer {
            id,
            name,
            planned_start,
            planned_end,
            started,
        } => CoreActivatedTimelineElementView::Buffer {
            id,
            name,
            planned_start,
            planned_end,
            started,
        },
    }
}

fn core_timeline_element_view_from_contracts(view: TimelineElementInfo) -> CoreTimelineElementView {
    match view {
        TimelineElementInfo::Segment {
            id,
            name,
            planned_start,
            planned_end,
        } => CoreTimelineElementView::Segment {
            id,
            name,
            planned_start,
            planned_end,
        },
        TimelineElementInfo::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        } => CoreTimelineElementView::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        },
    }
}

fn core_task_view_from_contracts(view: TaskInfo) -> CoreTaskView {
    CoreTaskView {
        id: view.id,
        title: view.title,
        note: view.note,
        segment_id: view.segment_id,
        status: view.status,
    }
}
