use todorailway_contracts::{
    ActionCommandSpec, ActionKind, ActionParameterCandidate, ActivatedTimelineElementView,
    DispatcherView, OperationInfo, ScheduleView, TaskView, TimelineElementView, TrainPathView,
};
use todorailway_core::dispatch_session::dto::{
    CoreActivatedTimelineElementView, CoreDispatcherView, CoreSchedueleView, CoreTaskView,
    CoreTimelineElementView, CoreTrainPathView,
};

pub(crate) fn operation_info_from_core(core_view: CoreDispatcherView) -> OperationInfo {
    let dispatcher_view = core_dispathcer_view_into_contracts(core_view);
    let available_actions = derive_available_actions(&dispatcher_view);
    OperationInfo {
        dispatcher_view,
        available_actions,
    }
}

pub(crate) fn operation_info_with_not_initialized() -> OperationInfo {
    let dispatcher_view = DispatcherView::NotInitialized;
    let available_actions = derive_available_actions(&dispatcher_view);
    OperationInfo {
        dispatcher_view,
        available_actions,
    }
}

pub(crate) fn core_dispathcer_view_into_contracts(core_view: CoreDispatcherView) -> DispatcherView {
    match core_view {
        CoreDispatcherView::BeforeDepature {
            schedule,
            next_train_path,
            following_train_paths,
        } => DispatcherView::BeforeDepature {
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
            timeline_element: core_activated_timeline_element_view_into_contracts(timeline_element),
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

pub(crate) fn core_schedule_view_into_contracts(core_view: CoreSchedueleView) -> ScheduleView {
    ScheduleView {
        id: core_view.id,
        name: core_view.name,
    }
}

pub(crate) fn core_train_path_view_into_contracts(core_view: CoreTrainPathView) -> TrainPathView {
    TrainPathView {
        id: core_view.id,
        name: core_view.name,
        train_type: core_view.train_type,
        planned_start: core_view.planned_start,
        planned_end: core_view.planned_end,
    }
}

pub(crate) fn core_activated_timeline_element_view_into_contracts(
    core_view: CoreActivatedTimelineElementView,
) -> ActivatedTimelineElementView {
    match core_view {
        CoreActivatedTimelineElementView::Segment {
            id,
            name,
            started,
            planned_start,
            planned_end,
        } => ActivatedTimelineElementView::Segment {
            id,
            name,
            started,
            planned_start,
            planned_end,
        },
        CoreActivatedTimelineElementView::Buffer {
            id,
            name,
            started,
            planned_start,
            planned_end,
        } => ActivatedTimelineElementView::Buffer {
            id,
            name,
            started,
            planned_start,
            planned_end,
        },
    }
}

pub(crate) fn core_timeline_element_view_into_contracts(
    core_view: CoreTimelineElementView,
) -> TimelineElementView {
    match core_view {
        CoreTimelineElementView::Segment {
            id,
            name,
            planned_start,
            planned_end,
        } => TimelineElementView::Segment {
            id,
            name,
            planned_start,
            planned_end,
        },
        CoreTimelineElementView::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        } => TimelineElementView::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        },
    }
}
pub(crate) fn core_task_view_into_contracts(core_view: CoreTaskView) -> TaskView {
    TaskView {
        id: core_view.id,
        title: core_view.title,
        note: core_view.note,
        segment_id: core_view.segment_id,
        status: core_view.status,
    }
}

/// TODO: ここのだいぶ肥大化しているし、ネストも深いので、もう少し分割してもいいかも
pub fn derive_available_actions(dispatcher_view: &DispatcherView) -> Vec<ActionCommandSpec> {
    match dispatcher_view {
        DispatcherView::NotInitialized => vec![ActionCommandSpec {
            kind: ActionKind::InitFromNow,
            parameter_candidate: ActionParameterCandidate::None,
        }],
        DispatcherView::BeforeDepature { .. } => vec![ActionCommandSpec {
            kind: ActionKind::Start,
            parameter_candidate: ActionParameterCandidate::None,
        }],
        DispatcherView::Running {
            tasks,
            timeline_element,
            ..
        } => vec![
            ActionCommandSpec {
                kind: ActionKind::Kill,
                parameter_candidate: ActionParameterCandidate::None,
            },
            ActionCommandSpec {
                kind: ActionKind::Next,
                parameter_candidate: ActionParameterCandidate::None,
            },
            ActionCommandSpec {
                kind: ActionKind::CompleteTask,
                parameter_candidate: ActionParameterCandidate::CompleteTask {
                    tasks: tasks
                        .iter()
                        .filter(|task| {
                            task.segment_id
                                .map(|id| id == timeline_element.id())
                                .unwrap_or(true) // グローバルタスクも対象とするため、segment_idがNoneのタスクも含める
                        })
                        .map(|t| TaskView {
                            id: t.id,
                            title: t.title.clone(),
                            note: t.note.clone(),
                            segment_id: t.segment_id,
                            status: t.status.clone(),
                        })
                        .collect(),
                },
            },
            ActionCommandSpec {
                kind: ActionKind::Delay,
                parameter_candidate: ActionParameterCandidate::Delay {
                    delay_minutes_presets: [1, 5, 10],
                },
            },
            ActionCommandSpec {
                kind: ActionKind::RequestReplan,
                parameter_candidate: ActionParameterCandidate::None,
            },
        ],
        DispatcherView::Finished { .. } => vec![ActionCommandSpec {
            kind: ActionKind::Terminate,
            parameter_candidate: ActionParameterCandidate::None,
        }],
    }
}
