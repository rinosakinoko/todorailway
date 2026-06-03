use todorailway_core::models::{RawSchedule, RawTask, RawTimelineElement, RawTrainPath};
use todorailway_io::{IoBuffer, IoSchedule, IoSegment, IoTask, IoTimelineElement, IoTrainPath};

pub(crate) fn raw_schedule_into_io(raw: RawSchedule) -> IoSchedule {
    IoSchedule {
        id: raw.id,
        version: raw.version,
        name: raw.name,
        note: raw.note,
        is_archived: raw.is_archived,
        updated_at: raw.updated_at,
        train_paths: raw
            .train_paths
            .into_iter()
            .map(raw_train_path_into_io)
            .collect(),
        tasks: raw.tasks.into_iter().map(raw_task_into_io).collect(),
    }
}

pub(crate) fn raw_train_path_into_io(raw: RawTrainPath) -> IoTrainPath {
    IoTrainPath {
        id: raw.id,
        name: raw.name,
        train_type: raw.train_type,
        updated_at: raw.updated_at,
        timeline_elements: raw
            .timeline_elements
            .into_iter()
            .map(raw_timeline_element_into_io)
            .collect(),
    }
}

pub(crate) fn raw_timeline_element_into_io(raw: RawTimelineElement) -> IoTimelineElement {
    match raw {
        RawTimelineElement::Segment(s) => IoTimelineElement::Segment(IoSegment {
            id: s.id,
            name: s.name,
            note: s.note,
            start_time: s.start_time,
            end_time: s.end_time,
            updated_at: s.updated_at,
        }),
        RawTimelineElement::Buffer(b) => IoTimelineElement::Buffer(IoBuffer {
            id: b.id,
            name: b.name,
            start_time: b.start_time,
            end_time: b.end_time,
        }),
    }
}

pub(crate) fn raw_task_into_io(raw: RawTask) -> IoTask {
    IoTask {
        id: raw.id,
        title: raw.title,
        note: raw.note,
        updated_at: raw.updated_at,
        category_tag: raw.category_tag,
        segment_id: raw.segment_id,
    }
}
