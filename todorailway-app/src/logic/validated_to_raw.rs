// ----------------------
// Raw書き出し
// ----------------------

use chrono::{DateTime, Utc};
use todorailway_contracts::{
    RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath,
};
use todorailway_core::validated::{
    ValidatedSchedule, ValidatedTask, ValidatedTimeManager, ValidatedTimeRange,
    ValidatedTimelineElement, ValidatedTrainPath,
};

pub fn validated_schedule_to_raw(validated: &ValidatedSchedule) -> RawSchedule {
    RawSchedule {
        id: *validated.id(),
        name: validated.name().to_string(),
        note: validated.note().map(|note| note.to_string()),
        is_archived: validated.is_archived(),
        updated_at: validated.updated_at().copied(),
        train_paths: validated
            .train_paths()
            .map(validated_train_path_to_raw)
            .collect(),
        tasks: validated.tasks().map(validated_task_to_raw).collect(),
    }
}
pub fn validated_train_path_to_raw(validated: &ValidatedTrainPath) -> RawTrainPath {
    RawTrainPath {
        id: *validated.id(),
        name: validated.name().to_string(),
        train_type: validated.train_type().clone(),
        updated_at: validated.updated_at().copied(),
        timeline_elements: validated
            .timeline_elements()
            .map(validated_timeline_element_to_raw)
            .collect(),
    }
}

pub fn validated_timeline_element_to_raw(
    validated: &ValidatedTimelineElement,
) -> RawTimelineElement {
    match validated {
        ValidatedTimelineElement::Segment(s) => {
            let TimeManagerRawParts {
                planned_start,
                planned_end,
                actual_start,
                actual_end,
                delay_reason,
            } = validated_time_manager_to_raw_parts(s.time_manager());

            RawTimelineElement::Segment(RawSegment {
                id: *s.id(),
                name: s.name().to_string(),
                note: s.note().map(|note| note.to_string()),
                planned_start_time: planned_start,
                planned_end_time: planned_end,
                actual_start_time: actual_start,
                actual_end_time: actual_end,
                delay_reason,
                timeline_element_status: s.timeline_element_status().clone(),
                updated_at: s.updated_at().copied(),
            })
        }
        ValidatedTimelineElement::Buffer(b) => {
            let (p_start, p_end) = validated_time_range_to_raw_parts(b.planned_time_range());
            RawTimelineElement::Buffer(RawBuffer {
                id: *b.id(),
                name: b.name().map(|name| name.to_string()),
                timeline_element_status: b.timeline_element_status().clone(),
                planned_start_time: p_start,
                planned_end_time: p_end,
            })
        }
    }
}

pub fn validated_task_to_raw(validated: &ValidatedTask) -> RawTask {
    RawTask {
        id: *validated.id(),
        title: validated.title().to_string(),
        note: validated.note().map(|note| note.to_string()),
        task_status: validated.task_status().clone(),
        category_tag: validated.category_tag().copied(),
        updated_at: validated.updated_at().copied(),
        segment_id: validated.segment_id().copied(),
    }
}

#[derive(Debug, Clone)]
pub struct TimeManagerRawParts {
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
    pub actual_start: Option<DateTime<Utc>>,
    pub actual_end: Option<DateTime<Utc>>,
    pub delay_reason: Option<String>,
}

// &self -> (start, end)
pub fn validated_time_range_to_raw_parts(
    validated: &ValidatedTimeRange,
) -> (DateTime<Utc>, DateTime<Utc>) {
    (validated.start(), validated.end())
}

// ----------------------
// Raw書き出し
// ----------------------
pub fn validated_time_manager_to_raw_parts(
    validated: &ValidatedTimeManager,
) -> TimeManagerRawParts {
    let (p_start, p_end) = validated_time_range_to_raw_parts(validated.planned());
    let actual = validated.actual().map(validated_time_range_to_raw_parts);

    // 学習メモ：返り値が複雑になるのならば、構造体として定義してしまおう。
    TimeManagerRawParts {
        planned_start: p_start,
        planned_end: p_end,
        actual_start: actual.map(|a| a.0),
        actual_end: actual.map(|a| a.1),
        delay_reason: validated.delay_reason().map(|r| r.to_string()),
    }
}
