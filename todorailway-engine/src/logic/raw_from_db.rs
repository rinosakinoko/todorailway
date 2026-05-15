use todorailway_core::models::{
    RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath,
};
use todorailway_io::{DbSchedule, DbTask, DbTimelineElement, DbTrainPath};
use todorailway_types::{ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId};

pub(crate) fn raw_schedule_from_db(db_raw: DbSchedule) -> RawSchedule {
    RawSchedule {
        id: ScheduleId::new(db_raw.id),
        version: ScheduleVersionId::new(db_raw.version),
        name: db_raw.name,
        note: db_raw.note,
        is_archived: db_raw.is_archived,
        updated_at: db_raw.updated_at,
        train_paths: db_raw
            .train_paths
            .into_iter()
            .map(raw_train_path_from_db)
            .collect(),
        tasks: db_raw.tasks.into_iter().map(raw_task_from_db).collect(),
    }
}

pub(crate) fn raw_train_path_from_db(db_raw: DbTrainPath) -> RawTrainPath {
    RawTrainPath {
        id: TrainPathId::new(db_raw.id),
        name: db_raw.name,
        train_type: db_raw.train_type,
        updated_at: db_raw.updated_at,
        timeline_elements: db_raw
            .timeline_elements
            .into_iter()
            .map(raw_timeline_element_from_db)
            .collect(),
    }
}

pub(crate) fn raw_timeline_element_from_db(db_raw: DbTimelineElement) -> RawTimelineElement {
    match db_raw {
        DbTimelineElement::Segment(s) => RawTimelineElement::Segment(RawSegment {
            id: TimelineElementId::new(s.id),
            name: s.name,
            note: s.note,
            start_time: s.start_time,
            end_time: s.end_time,
            updated_at: s.updated_at,
        }),
        DbTimelineElement::Buffer(b) => RawTimelineElement::Buffer(RawBuffer {
            id: TimelineElementId::new(b.id),
            name: b.name,
            start_time: b.start_time,
            end_time: b.end_time,
        }),
    }
}

pub(crate) fn raw_task_from_db(db_raw: DbTask) -> RawTask {
    RawTask {
        id: TaskId::new(db_raw.id),
        title: db_raw.title,
        note: db_raw.note,
        segment_id: db_raw.segment_id.map(TimelineElementId::new),
        updated_at: db_raw.updated_at,
        category_tag: db_raw.category_tag,
    }
}
