use todorailway_contracts::{
    ActionKind, AppInfo, DispatcherInfo, ScheduleInfo, TaskInfo, TimelineElementInfo, TrainPathInfo,
};
use todorailway_core::{
    dispatcher_info::{
        CoreSchedueleInfo, CoreTaskInfo, CoreTimelineElementInfo, CoreTrainPathInfo,
    },
    models::dispatcher_info::CoreDispatcherInfo,
};

pub fn app_info_from_core(core_info: CoreDispatcherInfo) -> AppInfo {
    let d_info = core_dispathcer_info_into_contracts(core_info);
    let available_actions = derive_available_actions(&d_info);
    AppInfo {
        info: d_info,
        available_actions,
    }
}

fn derive_available_actions(dispatcher_info: &DispatcherInfo) -> Vec<ActionKind> {
    match dispatcher_info {
        DispatcherInfo::Idle { .. } => vec![ActionKind::InitFromJson, ActionKind::InitFromNow],
        DispatcherInfo::Pending { .. } => vec![ActionKind::Start, ActionKind::Kill],
        DispatcherInfo::Running { .. } => vec![
            ActionKind::End,
            ActionKind::CompleteTask,
            ActionKind::Delay,
            ActionKind::RequestReplan,
        ],
    }
}

fn core_dispathcer_info_into_contracts(core_info: CoreDispatcherInfo) -> DispatcherInfo {
    match core_info {
        CoreDispatcherInfo::Idle { schedule } => DispatcherInfo::Idle {
            schedule: core_schedule_info_into_contracts(schedule),
        },
        CoreDispatcherInfo::Pending {
            schedule,
            train_path,
        } => DispatcherInfo::Pending {
            schedule: core_schedule_info_into_contracts(schedule),
            train_path: core_train_path_info_into_contracts(train_path),
        },
        CoreDispatcherInfo::Running {
            schedule,
            train_path,
            timeline_element,
            tasks,
        } => DispatcherInfo::Running {
            schedule: core_schedule_info_into_contracts(schedule),
            train_path: core_train_path_info_into_contracts(train_path),
            timeline_element: core_timeline_element_info_into_contracts(timeline_element),
            tasks: tasks
                .into_iter()
                .map(core_task_info_into_contracts)
                .collect(),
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

fn core_task_info_into_contracts(core_info: CoreTaskInfo) -> TaskInfo {
    TaskInfo {
        id: core_info.id,
        title: core_info.title,
        note: core_info.note,
    }
}
