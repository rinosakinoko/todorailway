use chrono::{DateTime, Utc};

use crate::{
    dispatch_session::info::{
        CoreActivatedTimelineElementInfo, CoreSchedueleInfo, CoreTaskInfo, CoreTimelineElementInfo,
        CoreTrainPathInfo,
    },
    models::validated::{
        ValidatedSchedule, ValidatedTask, ValidatedTimelineElement, ValidatedTrainPath,
    },
};

pub(crate) fn validated_schedule_to_core_info(schedule: &ValidatedSchedule) -> CoreSchedueleInfo {
    CoreSchedueleInfo {
        id: *schedule.key().schedule_uuid(),
        name: schedule.name().into(),
    }
}

pub(crate) fn validated_path_to_core_info(path: &ValidatedTrainPath) -> CoreTrainPathInfo {
    CoreTrainPathInfo {
        id: *path.id(),
        name: path.name().into(),
        train_type: path.train_type().clone(),
        planned_start: path.planned_time_range().start(),
        planned_end: path.planned_time_range().end(),
    }
}

pub(crate) fn validated_elem_to_core_info(
    elem: &ValidatedTimelineElement,
) -> CoreTimelineElementInfo {
    match elem {
        ValidatedTimelineElement::Segment(s) => CoreTimelineElementInfo::Segment {
            id: *s.id(),
            name: s.name().into(),
            planned_start: s.time_manager().planned().start(),
            planned_end: s.time_manager().planned().end(),
        },
        ValidatedTimelineElement::Buffer(b) => CoreTimelineElementInfo::Buffer {
            id: *b.id(),
            name: b.name().map(Into::into),
            planned_start: b.planned_time_range().start(),
            planned_end: b.planned_time_range().end(),
        },
    }
}

pub(crate) fn validated_task_to_core_info(task: &ValidatedTask) -> CoreTaskInfo {
    CoreTaskInfo {
        id: *task.id(),
        title: task.title().into(),
        note: task.note().map(Into::into),
        segment_id: task.segment_id().copied(),
        status: task.task_status().clone(),
    }
}

pub(crate) fn generate_activated_elem_core_info(
    elem: &ValidatedTimelineElement,
    started: DateTime<Utc>,
) -> CoreActivatedTimelineElementInfo {
    match elem {
        ValidatedTimelineElement::Segment(s) => CoreActivatedTimelineElementInfo::Segment {
            id: *s.id(),
            name: s.name().into(),
            started,
            planned_start: s.time_manager().planned().start(),
            planned_end: s.time_manager().planned().end(),
        },
        ValidatedTimelineElement::Buffer(b) => CoreActivatedTimelineElementInfo::Buffer {
            id: *b.id(),
            name: b.name().map(Into::into),
            started,
            planned_start: b.planned_time_range().start(),
            planned_end: b.planned_time_range().end(),
        },
    }
}
