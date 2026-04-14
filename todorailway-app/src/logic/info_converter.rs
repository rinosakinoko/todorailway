use todorailway_contracts::{
    ActionCommandSpec, ActionKind, ActionParameterCandidate, DispatcherInfo,
    NextTimelineElementInfo, OperationInfo, ScheduleInfo, TaskInfo, TimelineElementInfo,
    TrainPathInfo,
};
use todorailway_core::{
    dispatcher_info::{
        CoreNextTimelineElementInfo, CoreSchedueleInfo, CoreTaskInfo, CoreTimelineElementInfo,
        CoreTrainPathInfo,
    },
    models::dispatcher_info::CoreDispatcherInfo,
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

fn core_dispathcer_info_into_contracts(core_info: CoreDispatcherInfo) -> DispatcherInfo {
    match core_info {
        CoreDispatcherInfo::BeforeDepature {
            schedule,
            next_train_path,
        } => DispatcherInfo::BeforeDepature {
            schedule: core_schedule_info_into_contracts(schedule),
            next_train_path: core_train_path_info_into_contracts(next_train_path),
        },
        CoreDispatcherInfo::Stopping {
            schedule,
            train_path,
        } => DispatcherInfo::Stopping {
            schedule: core_schedule_info_into_contracts(schedule),
            train_path: core_train_path_info_into_contracts(train_path),
        },
        CoreDispatcherInfo::Running {
            schedule,
            train_path,
            timeline_element,
            next_timeline_element,
            tasks,
        } => DispatcherInfo::Running {
            schedule: core_schedule_info_into_contracts(schedule),
            train_path: core_train_path_info_into_contracts(train_path),
            timeline_element: core_timeline_element_info_into_contracts(timeline_element),
            tasks: tasks
                .into_iter()
                .map(core_task_info_into_contracts)
                .collect(),
            next_timeline_element: next_timeline_element
                .map(core_next_timeline_element_info_into_contracts),
        },
        CoreDispatcherInfo::Finished { schedule } => DispatcherInfo::Finished {
            schedule: core_schedule_info_into_contracts(schedule),
        },
    }
}

fn core_schedule_info_into_contracts(core_info: CoreSchedueleInfo) -> ScheduleInfo {
    ScheduleInfo {
        id: core_info.id,
        name: core_info.name,
    }
}

fn core_train_path_info_into_contracts(core_info: CoreTrainPathInfo) -> TrainPathInfo {
    TrainPathInfo {
        id: core_info.id,
        name: core_info.name,
        train_type: core_info.train_type,
    }
}

fn core_timeline_element_info_into_contracts(
    core_info: CoreTimelineElementInfo,
) -> TimelineElementInfo {
    match core_info {
        CoreTimelineElementInfo::Segment { id, name, start } => {
            TimelineElementInfo::Segment { id, name, start }
        }
        CoreTimelineElementInfo::Buffer { id, name, start } => {
            TimelineElementInfo::Buffer { id, name, start }
        }
    }
}

fn core_next_timeline_element_info_into_contracts(
    core_info: CoreNextTimelineElementInfo,
) -> NextTimelineElementInfo {
    match core_info {
        CoreNextTimelineElementInfo::Segment { id, name } => {
            NextTimelineElementInfo::Segment { id, name }
        }
        CoreNextTimelineElementInfo::Buffer { id, name } => {
            NextTimelineElementInfo::Buffer { id, name }
        }
    }
}
fn core_task_info_into_contracts(core_info: CoreTaskInfo) -> TaskInfo {
    TaskInfo {
        id: core_info.id,
        title: core_info.title,
        note: core_info.note,
        segment_id: core_info.segment_id,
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
        DispatcherInfo::Stopping { .. } => vec![
            // TODO: 次のTimelineElementがないなら、Nextは表示しないようにしたいね。
            ActionCommandSpec {
                kind: ActionKind::Next,
                parameter_candidate: ActionParameterCandidate::None,
            },
            ActionCommandSpec {
                kind: ActionKind::Kill,
                parameter_candidate: ActionParameterCandidate::None,
            },
        ],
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
            kind: ActionKind::Kill,
            parameter_candidate: ActionParameterCandidate::None,
        }],
    }
}
