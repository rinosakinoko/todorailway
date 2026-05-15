use todorailway_contracts::{
    ActivatedTimelineElementView, DispatcherView, ScheduleView, TaskView, TimelineElementView,
    TrainPathView,
};
use todorailway_core::dispatch_session::dto::{
    CoreActivatedTimelineElementView, CoreDispatcherView, CoreSchedueleView, CoreTaskView,
    CoreTimelineElementView, CoreTrainPathView,
};

use crate::error::AppError;

pub(crate) fn core_dispatcher_view_from_contracts(
    view: DispatcherView,
) -> Result<CoreDispatcherView, AppError> {
    match view {
        DispatcherView::NotInitialized => Err(AppError::ViewInvertFailed {
            current_state: "NotInitialized".into(),
        }),
        DispatcherView::BeforeDepature {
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
        DispatcherView::Running {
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
        DispatcherView::Finished { schedule } => Ok(CoreDispatcherView::Finished {
            schedule: core_schedule_view_from_contracts(schedule),
        }),
    }
}

fn core_schedule_view_from_contracts(view: ScheduleView) -> CoreSchedueleView {
    CoreSchedueleView {
        key: view.key,
        name: view.name,
    }
}

fn core_train_path_view_from_contracts(view: TrainPathView) -> CoreTrainPathView {
    CoreTrainPathView {
        id: view.id,
        name: view.name,
        train_type: view.train_type,
        start: view.start,
        end: view.end,
    }
}

fn core_activated_timeline_element_view_from_contracts(
    view: ActivatedTimelineElementView,
) -> CoreActivatedTimelineElementView {
    match view {
        ActivatedTimelineElementView::Segment {
            id,
            name,
            start,
            end,
            started,
        } => CoreActivatedTimelineElementView::Segment {
            id,
            name,
            start,
            end,
            started,
        },
        ActivatedTimelineElementView::Buffer {
            id,
            name,
            start,
            end,
            started,
        } => CoreActivatedTimelineElementView::Buffer {
            id,
            name,
            start,
            end,
            started,
        },
    }
}

fn core_timeline_element_view_from_contracts(view: TimelineElementView) -> CoreTimelineElementView {
    match view {
        TimelineElementView::Segment {
            id,
            name,
            start,
            end,
        } => CoreTimelineElementView::Segment {
            id,
            name,
            start,
            end,
        },
        TimelineElementView::Buffer {
            id,
            name,
            start,
            end,
        } => CoreTimelineElementView::Buffer {
            id,
            name,
            start,
            end,
        },
    }
}

fn core_task_view_from_contracts(view: TaskView) -> CoreTaskView {
    CoreTaskView {
        id: view.id,
        title: view.title,
        note: view.note,
        segment_id: view.segment_id,
        status: view.status,
    }
}
