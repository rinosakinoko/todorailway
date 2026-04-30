use todorailway_contracts::{
    ActivatedTimelineElementInfo, DispatcherInfo, ScheduleInfo, TaskInfo, TimelineElementInfo,
    TrainPathInfo,
};
use todorailway_core::info::{
    CoreActivatedTimelineElementInfo, CoreDispatcherInfo, CoreSchedueleInfo, CoreTaskInfo,
    CoreTimelineElementInfo, CoreTrainPathInfo,
};

use crate::error::AppError;

pub(crate) fn core_dispatcher_info_from_contracts(
    info: DispatcherInfo,
) -> Result<CoreDispatcherInfo, AppError> {
    match info {
        DispatcherInfo::NotInitialized => Err(AppError::InfoInvertFailed {
            current_state: "NotInitialized".into(),
        }),
        DispatcherInfo::BeforeDepature {
            schedule,
            next_train_path,
            following_train_paths,
        } => Ok(CoreDispatcherInfo::BeforeDepature {
            schedule: core_schedule_info_from_contracts(schedule),
            next_train_path: core_train_path_info_from_contracts(next_train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_info_from_contracts)
                .collect(),
        }),
        DispatcherInfo::Running {
            schedule,
            train_path,
            following_train_paths,
            timeline_element,
            following_timeline_elements,
            tasks,
        } => Ok(CoreDispatcherInfo::Running {
            schedule: core_schedule_info_from_contracts(schedule),
            train_path: core_train_path_info_from_contracts(train_path),
            following_train_paths: following_train_paths
                .into_iter()
                .map(core_train_path_info_from_contracts)
                .collect(),
            timeline_element: core_activated_timeline_element_info_from_contracts(timeline_element),
            following_timeline_elements: following_timeline_elements
                .into_iter()
                .map(core_timeline_element_info_from_contracts)
                .collect(),
            tasks: tasks
                .into_iter()
                .map(core_task_info_from_contracts)
                .collect(),
        }),
        DispatcherInfo::Finished { schedule } => Ok(CoreDispatcherInfo::Finished {
            schedule: core_schedule_info_from_contracts(schedule),
        }),
    }
}

fn core_schedule_info_from_contracts(info: ScheduleInfo) -> CoreSchedueleInfo {
    CoreSchedueleInfo {
        id: info.id,
        name: info.name,
    }
}

fn core_train_path_info_from_contracts(info: TrainPathInfo) -> CoreTrainPathInfo {
    CoreTrainPathInfo {
        id: info.id,
        name: info.name,
        train_type: info.train_type,
        planned_start: info.planned_start,
        planned_end: info.planned_end,
    }
}

fn core_activated_timeline_element_info_from_contracts(
    info: ActivatedTimelineElementInfo,
) -> CoreActivatedTimelineElementInfo {
    match info {
        ActivatedTimelineElementInfo::Segment {
            id,
            name,
            planned_start,
            planned_end,
            started,
        } => CoreActivatedTimelineElementInfo::Segment {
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
        } => CoreActivatedTimelineElementInfo::Buffer {
            id,
            name,
            planned_start,
            planned_end,
            started,
        },
    }
}

fn core_timeline_element_info_from_contracts(info: TimelineElementInfo) -> CoreTimelineElementInfo {
    match info {
        TimelineElementInfo::Segment {
            id,
            name,
            planned_start,
            planned_end,
        } => CoreTimelineElementInfo::Segment {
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
        } => CoreTimelineElementInfo::Buffer {
            id,
            name,
            planned_start,
            planned_end,
        },
    }
}

fn core_task_info_from_contracts(info: TaskInfo) -> CoreTaskInfo {
    CoreTaskInfo {
        id: info.id,
        title: info.title,
        note: info.note,
        segment_id: info.segment_id,
        status: info.status,
    }
}
