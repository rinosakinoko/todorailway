use todorailway_core::models::{
    RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath,
};
use todorailway_io::{IoSchedule, IoTask, IoTimelineElement, IoTrainPath};

pub(crate) fn io_schedule_into_raw(io: IoSchedule) -> RawSchedule {
    RawSchedule {
        id: io.id,
        version: io.version,
        name: io.name,
        note: io.note,
        is_archived: io.is_archived,
        updated_at: io.updated_at,
        train_paths: io
            .train_paths
            .into_iter()
            .map(io_train_path_into_raw)
            .collect(),
        tasks: io.tasks.into_iter().map(io_task_into_raw).collect(),
    }
}

pub(crate) fn io_train_path_into_raw(io: IoTrainPath) -> RawTrainPath {
    RawTrainPath {
        id: io.id,
        name: io.name,
        train_type: io.train_type,
        updated_at: io.updated_at,
        timeline_elements: io
            .timeline_elements
            .into_iter()
            .map(io_timeline_element_into_raw)
            .collect(),
    }
}

pub(crate) fn io_timeline_element_into_raw(io: IoTimelineElement) -> RawTimelineElement {
    match io {
        IoTimelineElement::Segment(s) => RawTimelineElement::Segment(RawSegment {
            id: s.id,
            name: s.name,
            note: s.note,
            start_time: s.start_time,
            end_time: s.end_time,
            updated_at: s.updated_at,
        }),
        IoTimelineElement::Buffer(b) => RawTimelineElement::Buffer(RawBuffer {
            id: b.id,
            name: b.name,
            start_time: b.start_time,
            end_time: b.end_time,
        }),
    }
}

pub(crate) fn io_task_into_raw(io: IoTask) -> RawTask {
    RawTask {
        id: io.id,
        title: io.title,
        note: io.note,
        updated_at: io.updated_at,
        category_tag: io.category_tag,
        segment_id: io.segment_id,
    }
}
