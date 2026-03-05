use todorailway_contracts::{
    ActionCommandSpec, ActionKind, ActionParameterCandidate, DispatcherInfo, TaskInfo,
};

/// TODO: ここのだいぶ肥大化しているし、ネストも深いので、もう少し分割してもいいかも
pub(crate) fn derive_available_actions(dispatcher_info: &DispatcherInfo) -> Vec<ActionCommandSpec> {
    match dispatcher_info {
        DispatcherInfo::Idle { .. } => vec![
            ActionCommandSpec {
                kind: ActionKind::InitFromJson,
                parameter_candidate: ActionParameterCandidate::None,
            },
            ActionCommandSpec {
                kind: ActionKind::InitFromNow,
                parameter_candidate: ActionParameterCandidate::None,
            },
        ],
        DispatcherInfo::Pending { .. } => vec![
            ActionCommandSpec {
                kind: ActionKind::Start,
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
                kind: ActionKind::End,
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
    }
}
