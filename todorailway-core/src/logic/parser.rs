use crate::{
    error::{ProcessError, ValidationError},
    models::{
        common::{TimeManager, TimeRange},
        raw::{RawBuffer, RawSchedule, RawSegment, RawStaff, RawTask, RawTimelineElement},
        validated::{
            ValidatedBuffer, ValidatedSchedule, ValidatedSegment, ValidatedStaff, ValidatedTask,
            ValidatedTimelineElement,
        },
    },
};

/// prepare = parse + sort
pub fn prepare_raw_from_json(json: &str) -> Result<RawSchedule, ProcessError> {
    let raw: RawSchedule = serde_json::from_str(json)?;
    Ok(raw)
}

// 学習メモ: 責任の分散を意識して、各関数、スコープ内のコードの量を小さく保とう！
// 学習メモ: 意味が違うものは、コードが似ていても分けるべき。無闇矢鱈に共通化しないこと！
pub fn parse_schedule_from_raw(raw: RawSchedule) -> Result<ValidatedSchedule, ValidationError> {
    let RawSchedule {
        id,
        schedule_name,
        note,
        is_archived,
        updated_at,
        staffs,
    } = raw;

    let validated_staffs = staffs
        .into_iter()
        .map(parse_staff_from_raw)
        .collect::<Result<Vec<ValidatedStaff>, ValidationError>>()?;

    ValidatedSchedule::try_new(
        id,
        schedule_name,
        note,
        is_archived,
        updated_at,
        validated_staffs,
    )
}
fn parse_staff_from_raw(raw_staff: RawStaff) -> Result<ValidatedStaff, ValidationError> {
    let RawStaff {
        id,
        staff_name,
        type_name,
        updated_at,
        timeline_elements,
    } = raw_staff;

    let validated_timeline_elements = timeline_elements
        .into_iter()
        .map(parse_timeline_element_from_raw)
        .collect::<Result<Vec<ValidatedTimelineElement>, ValidationError>>()?;

    ValidatedStaff::try_new(
        id,
        staff_name,
        type_name,
        updated_at,
        validated_timeline_elements,
    )
}

fn parse_timeline_element_from_raw(
    raw_element: RawTimelineElement,
) -> Result<ValidatedTimelineElement, ValidationError> {
    let validated = match raw_element {
        RawTimelineElement::Segment(s) => {
            let validated_segment = parse_segment_from_raw(s)?;
            ValidatedTimelineElement::Segment(validated_segment)
        }
        RawTimelineElement::Buffer(b) => {
            let validated_buffer = parse_buffer_from_raw(b)?;
            ValidatedTimelineElement::Buffer(validated_buffer)
        }
    };
    Ok(validated)
}

fn parse_segment_from_raw(raw_segment: RawSegment) -> Result<ValidatedSegment, ValidationError> {
    let RawSegment {
        id,
        segment_name,
        note,
        planned_start_time,
        planned_end_time,
        actual_start_time,
        actual_end_time,
        delay_reason,
        segment_status,
        updated_at,
        tasks,
    } = raw_segment;

    let planned = TimeRange::new(planned_start_time, planned_end_time)?;

    let actual = if let (Some(start), Some(end)) = (actual_start_time, actual_end_time) {
        Some(TimeRange::new(start, end)?)
    } else {
        None
    };

    let time_manager = TimeManager::new(planned, actual, delay_reason);

    let validated_tasks = tasks
        .into_iter()
        .map(parse_task_from_raw) // mapには直接関数を記述することもできる！ただ、Fn,FnOnceとかの違いは意識してね
        .collect::<Result<Vec<ValidatedTask>, ValidationError>>()?;

    Ok(ValidatedSegment::new(
        id,
        segment_name,
        note,
        time_manager,
        segment_status,
        updated_at,
        validated_tasks,
    ))
}
fn parse_buffer_from_raw(raw_buffer: RawBuffer) -> Result<ValidatedBuffer, ValidationError> {
    let RawBuffer {
        id,
        buffer_name,
        planned_start_time,
        planned_end_time,
    } = raw_buffer;

    let time_range = TimeRange::new(planned_start_time, planned_end_time)?;

    Ok(ValidatedBuffer::new(id, buffer_name, time_range))
}
fn parse_task_from_raw(raw_task: RawTask) -> Result<ValidatedTask, ValidationError> {
    let RawTask {
        id,
        title,
        note,
        task_status,
        category_tag,
        updated_at,
    } = raw_task;

    Ok(ValidatedTask::new(
        id,
        title,
        note,
        task_status,
        category_tag,
        updated_at,
    ))
}
