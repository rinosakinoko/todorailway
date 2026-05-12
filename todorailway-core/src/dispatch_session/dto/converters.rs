use chrono::{DateTime, Utc};

use crate::{
    dispatch_session::dto::view::{
        CoreActivatedTimelineElementView, CoreSchedueleView, CoreTaskView, CoreTimelineElementView,
        CoreTrainPathView,
    },
    models::validated::{
        ValidatedSchedule, ValidatedTask, ValidatedTimelineElement, ValidatedTrainPath,
    },
};

pub(crate) fn validated_schedule_to_core_view(schedule: &ValidatedSchedule) -> CoreSchedueleView {
    CoreSchedueleView {
        id: *schedule.key().schedule_uuid(),
        name: schedule.name().into(),
    }
}

pub(crate) fn validated_path_to_core_view(path: &ValidatedTrainPath) -> CoreTrainPathView {
    CoreTrainPathView {
        id: *path.id(),
        name: path.name().into(),
        train_type: path.train_type().clone(),
        planned_start: path.planned_time_range().start(),
        planned_end: path.planned_time_range().end(),
    }
}

pub(crate) fn validated_elem_to_core_view(
    elem: &ValidatedTimelineElement,
) -> CoreTimelineElementView {
    match elem {
        ValidatedTimelineElement::Segment(s) => CoreTimelineElementView::Segment {
            id: *s.id(),
            name: s.name().into(),
            planned_start: s.time_manager().planned().start(),
            planned_end: s.time_manager().planned().end(),
        },
        ValidatedTimelineElement::Buffer(b) => CoreTimelineElementView::Buffer {
            id: *b.id(),
            name: b.name().map(Into::into),
            planned_start: b.planned_time_range().start(),
            planned_end: b.planned_time_range().end(),
        },
    }
}

pub(crate) fn validated_task_to_core_view(task: &ValidatedTask) -> CoreTaskView {
    CoreTaskView {
        id: *task.id(),
        title: task.title().into(),
        note: task.note().map(Into::into),
        segment_id: task.segment_id().copied(),
        status: task.task_status().clone(),
    }
}

pub(crate) fn generate_activated_elem_core_view(
    elem: &ValidatedTimelineElement,
    started: DateTime<Utc>,
) -> CoreActivatedTimelineElementView {
    match elem {
        ValidatedTimelineElement::Segment(s) => CoreActivatedTimelineElementView::Segment {
            id: *s.id(),
            name: s.name().into(),
            started,
            planned_start: s.time_manager().planned().start(),
            planned_end: s.time_manager().planned().end(),
        },
        ValidatedTimelineElement::Buffer(b) => CoreActivatedTimelineElementView::Buffer {
            id: *b.id(),
            name: b.name().map(Into::into),
            started,
            planned_start: b.planned_time_range().start(),
            planned_end: b.planned_time_range().end(),
        },
    }
}
