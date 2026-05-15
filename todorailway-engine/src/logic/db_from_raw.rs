use todorailway_core::models::{RawSchedule, RawTask, RawTimelineElement, RawTrainPath};
use todorailway_io::{DbBuffer, DbSchedule, DbSegment, DbTask, DbTimelineElement, DbTrainPath};

pub(crate) fn db_schedule_from_raw(raw: RawSchedule) -> DbSchedule {
    DbSchedule {
        id: *raw.id.as_uuid(),
        version: raw.version.value(),
        name: raw.name,
        note: raw.note,
        is_archived: raw.is_archived,
        updated_at: raw.updated_at,
        train_paths: raw
            .train_paths
            .into_iter()
            .map(db_train_path_from_raw)
            .collect(),
        tasks: raw.tasks.into_iter().map(db_task_from_raw).collect(),
    }
}

pub(crate) fn db_train_path_from_raw(raw: RawTrainPath) -> DbTrainPath {
    DbTrainPath {
        id: *raw.id.as_uuid(),
        name: raw.name,
        train_type: raw.train_type,
        updated_at: raw.updated_at,
        timeline_elements: raw
            .timeline_elements
            .into_iter()
            .map(db_timeline_element_from_raw)
            .collect(),
    }
}

pub(crate) fn db_timeline_element_from_raw(raw: RawTimelineElement) -> DbTimelineElement {
    match raw {
        RawTimelineElement::Segment(s) => DbTimelineElement::Segment(DbSegment {
            id: *s.id.as_uuid(),
            name: s.name,
            note: s.note,
            start_time: s.start_time,
            end_time: s.end_time,
            updated_at: s.updated_at,
        }),
        RawTimelineElement::Buffer(b) => DbTimelineElement::Buffer(DbBuffer {
            id: *b.id.as_uuid(),
            name: b.name,
            start_time: b.start_time,
            end_time: b.end_time,
        }),
    }
}

pub(crate) fn db_task_from_raw(raw: RawTask) -> DbTask {
    DbTask {
        id: *raw.id.as_uuid(),
        title: raw.title,
        note: raw.note,
        updated_at: raw.updated_at,
        category_tag: raw.category_tag,
        segment_id: raw.segment_id.map(|id| *id.as_uuid()),
    }
}
