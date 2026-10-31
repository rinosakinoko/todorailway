use todorailway_contracts::{
    ActivatedTimelineElementView, DispatchCommandCandidate, DispatchSessionInfo, DispatcherView,
    ScheduleDispatchView, TaskDispatchView, TimelineElementDispatchView, TrainPathDispatchView,
};
use todorailway_core::dispatch_session::{
    ActivatedTimelineElementView as CoreActivatedTimelineElementView,
    DispatcherView as CoreDispatcherView, SchedueleDispatchView as CoreSchedueleView,
    TaskDispatchView as CoreTaskView, TimelineElementDispatchView as CoreTimelineElementView,
    TrainPathDispatchView as CoreTrainPathView,
};

pub(crate) fn dispatch_session_info_from_core(
    core_view: CoreDispatcherView,
) -> DispatchSessionInfo {
    let dispatcher_view = core_dispathcer_view_into_contracts(core_view);
    let available_commands = derive_available_commands(&dispatcher_view);
    DispatchSessionInfo {
        dispatcher_view,
        available_commands,
    }
}

pub(crate) fn core_dispathcer_view_into_contracts(core_view: CoreDispatcherView) -> DispatcherView {
    match core_view {
        CoreDispatcherView::BeforeDeparture {
            schedule,
            next_train_path,
            following_train_paths,
        } => DispatcherView::BeforeDeparture {
            schedule: core_schedule_view_into_contracts(schedule),
            next_train_path: core_train_path_view_into_contracts(next_train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_view_into_contracts)
                .collect(),
        },
        CoreDispatcherView::Running {
            schedule,
            train_path,
            following_train_paths,
            timeline_element,
            following_timeline_elements,
            tasks,
        } => DispatcherView::Running {
            schedule: core_schedule_view_into_contracts(schedule),
            train_path: core_train_path_view_into_contracts(train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_view_into_contracts)
                .collect(),
            activated_timeline_element: core_activated_timeline_element_view_into_contracts(
                timeline_element,
            ),
            following_timeline_elements: following_timeline_elements
                .into_iter()
                .map(core_timeline_element_view_into_contracts)
                .collect(),
            tasks: tasks
                .into_iter()
                .map(core_task_view_into_contracts)
                .collect(),
        },
        CoreDispatcherView::Finished { schedule } => DispatcherView::Finished {
            schedule: core_schedule_view_into_contracts(schedule),
        },
    }
}

pub(crate) fn core_schedule_view_into_contracts(
    core_view: CoreSchedueleView,
) -> ScheduleDispatchView {
    ScheduleDispatchView {
        key: core_view.key,
        name: core_view.name,
    }
}

pub(crate) fn core_train_path_view_into_contracts(
    core_view: CoreTrainPathView,
) -> TrainPathDispatchView {
    TrainPathDispatchView {
        id: core_view.id,
        name: core_view.name,
        train_type: core_view.train_type,
        start: core_view.start.into(),
        end: core_view.end.into(),
    }
}

pub(crate) fn core_activated_timeline_element_view_into_contracts(
    core_view: CoreActivatedTimelineElementView,
) -> ActivatedTimelineElementView {
    ActivatedTimelineElementView {
        id: core_view.id,
        name: core_view.name,
        note: core_view.note,
        segment_start: core_view.segment_start.into(),
        buffer_start: core_view.buffer_start.into(),
        segment_started: core_view.segment_started.into(),
        buffer_started: core_view.buffer_started.map(Into::into),
        end: core_view.end.into(),
    }
}

pub(crate) fn core_timeline_element_view_into_contracts(
    core_view: CoreTimelineElementView,
) -> TimelineElementDispatchView {
    TimelineElementDispatchView {
        id: core_view.id,
        name: core_view.name,
        note: core_view.note,
        segment_start: core_view.segment_start.into(),
        buffer_start: core_view.buffer_start.into(),
        end: core_view.end.into(),
    }
}
pub(crate) fn core_task_view_into_contracts(core_view: CoreTaskView) -> TaskDispatchView {
    TaskDispatchView {
        id: core_view.id,
        title: core_view.title,
        note: core_view.note,
        element_id: core_view.element_id,
        status: core_view.status,
    }
}

/// TODO: ここのだいぶ肥大化しているし、ネストも深いので、もう少し分割してもいいかも
pub(crate) fn derive_available_commands(
    dispatcher_view: &DispatcherView,
) -> Vec<DispatchCommandCandidate> {
    match dispatcher_view {
        DispatcherView::BeforeDeparture { .. } => vec![
            DispatchCommandCandidate::TemporarilyClose,
            DispatchCommandCandidate::Progress,
        ],

        DispatcherView::Running {
            tasks,
            activated_timeline_element: timeline_element,
            ..
        } => vec![
            DispatchCommandCandidate::TemporarilyClose,
            DispatchCommandCandidate::Progress,
            DispatchCommandCandidate::CompleteTask {
                tasks: tasks
                    .iter()
                    .filter(|task| {
                        task.element_id
                            .map(|id| id == timeline_element.id)
                            .unwrap_or(true) // グローバルタスクも対象とするため、element_idがNoneのタスクも含める
                    })
                    .map(|t| TaskDispatchView {
                        id: t.id,
                        title: t.title.clone(),
                        note: t.note.clone(),
                        element_id: t.element_id,
                        status: t.status.clone(),
                    })
                    .collect(),
            },
        ],
        DispatcherView::Finished { .. } => vec![DispatchCommandCandidate::Terminate],
    }
}
