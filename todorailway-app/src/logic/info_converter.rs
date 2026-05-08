use todorailway_contracts::{
    ActionCommandSpec, ActionKind, ActionParameterCandidate, ActivatedTimelineElementInfo,
    DispatcherInfo, OperationInfo, ScheduleInfo, TaskInfo, TimelineElementInfo, TrainPathInfo,
};
use todorailway_core::info::{
    CoreActivatedTimelineElementInfo, CoreDispatcherInfo, CoreSchedueleInfo, CoreTaskInfo,
    CoreTimelineElementInfo, CoreTrainPathInfo,
};

pub(crate) fn operation_info_from_core(core_info: CoreDispatcherInfo) -> OperationInfo {
    let dispatcher_info = core_dispathcer_info_into_contracts(core_info);
    let available_actions = derive_available_actions(&dispatcher_info);
    OperationInfo {
        dispatcher_info,
        available_actions,
    }
}

pub(crate) fn operation_info_with_not_initialized() -> OperationInfo {
    let dispatcher_info = DispatcherInfo::NotInitialized;
    let available_actions = derive_available_actions(&dispatcher_info);
    OperationInfo {
        dispatcher_info,
        available_actions,
    }
}

pub(crate) fn core_dispathcer_info_into_contracts(core_info: CoreDispatcherInfo) -> DispatcherInfo {
    match core_info {
        CoreDispatcherInfo::BeforeDepature {
            schedule,
            next_train_path,
            following_train_paths,
        } => DispatcherInfo::BeforeDepature {
            schedule: core_schedule_info_into_contracts(schedule),
            next_train_path: core_train_path_info_into_contracts(next_train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_info_into_contracts)
                .collect(),
        },
        CoreDispatcherInfo::Running {
            schedule,
            train_path,
            following_train_paths,
            timeline_element,
            following_timeline_elements,
            tasks,
        } => DispatcherInfo::Running {
            schedule: core_schedule_info_into_contracts(schedule),
            train_path: core_train_path_info_into_contracts(train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_info_into_contracts)
                .collect(),
            timeline_element: core_activated_timeline_element_info_into_contracts(timeline_element),
            following_timeline_elements: following_timeline_elements
                .into_iter()
                .map(core_timeline_element_info_into_contracts)
                .collect(),
            tasks: tasks
                .into_iter()
                .map(core_task_info_into_contracts)
                .collect(),
        },
        CoreDispatcherInfo::Finished { schedule } => DispatcherInfo::Finished {
            schedule: core_schedule_info_into_contracts(schedule),
        },
    }
}

pub(crate) fn core_schedule_info_into_contracts(core_info: CoreSchedueleInfo) -> ScheduleInfo {
    ScheduleInfo {
        id: core_info.id,
        name: core_info.name,
    }
}

pub(crate) fn core_train_path_info_into_contracts(core_info: CoreTrainPathInfo) -> TrainPathInfo {
    TrainPathInfo {
        id: core_info.id,
        name: core_info.name,
        train_type: core_info.train_type,
        planned_start: core_info.planned_start,
        planned_end: core_info.planned_end,
    }
}

pub(crate) fn core_activated_timeline_element_info_into_contracts(
    core_info: CoreActivatedTimelineElementInfo,
) -> ActivatedTimelineElementInfo {
    match core_info {
        CoreActivatedTimelineElementInfo::Segment {
            id,
            name,
            started,
            planned_start,
            planned_end,
        } => ActivatedTimelineElementInfo::Segment {
            id,
            name,
            started,
            planned_start,
            planned_end,
        },
        CoreActivatedTimelineElementInfo::Buffer {
            id,
            name,
            started,
            planned_start,
            planned_end,
        } => ActivatedTimelineElementInfo::Buffer {
            id,
            name,
            started,
            planned_start,
            planned_end,
        },
    }
}

pub(crate) fn core_timeline_element_info_into_contracts(
    core_info: CoreTimelineElementInfo,
) -> TimelineElementInfo {
    match core_info {
        CoreTimelineElementInfo::Segment {
            id,
            name,
            planned_start,
            planned_end,
        } => TimelineElementInfo::Segment {
            id,
            name,
            planned_start,
            planned_end,
        },
        CoreTimelineElementInfo::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        } => TimelineElementInfo::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        },
    }
}
pub(crate) fn core_task_info_into_contracts(core_info: CoreTaskInfo) -> TaskInfo {
    TaskInfo {
        id: core_info.id,
        title: core_info.title,
        note: core_info.note,
        segment_id: core_info.segment_id,
        status: core_info.status,
    }
}

/// TODO: ここのだいぶ肥大化しているし、ネストも深いので、もう少し分割してもいいかも
pub fn derive_available_actions(dispatcher_info: &DispatcherInfo) -> Vec<ActionCommandSpec> {
    match dispatcher_info {
        DispatcherInfo::NotInitialized => vec![ActionCommandSpec {
            kind: ActionKind::InitFromNow,
            parameter_candidate: ActionParameterCandidate::None,
        }],
        DispatcherInfo::BeforeDepature { .. } => vec![ActionCommandSpec {
            kind: ActionKind::Start,
            parameter_candidate: ActionParameterCandidate::None,
        }],
        DispatcherInfo::Running {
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
                        .map(|t| TaskInfo {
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
        DispatcherInfo::Finished { .. } => vec![ActionCommandSpec {
            kind: ActionKind::Terminate,
            parameter_candidate: ActionParameterCandidate::None,
        }],
    }
}
