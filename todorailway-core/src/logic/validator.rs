use crate::{
    error::ValidationError,
    models::{
        common::{TimeManager, TimeRange},
        raw::{RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath},
        validated::{
            ValidatedBuffer, ValidatedSchedule, ValidatedSegment, ValidatedTask,
            ValidatedTimelineElement, ValidatedTrainPath,
        },
    },
};

// 学習メモ: 責任の分散を意識して、各関数、スコープ内のコードの量を小さく保とう！
// 学習メモ: 意味が違うものは、コードが似ていても分けるべき。無闇矢鱈に共通化しないこと！
pub fn validate_schedule_from_raw(raw: RawSchedule) -> Result<ValidatedSchedule, ValidationError> {
    let RawSchedule {
        id,
        schedule_name,
        note,
        is_archived,
        updated_at,
        train_paths,
    } = raw;

    let validated_train_paths = train_paths
        .into_iter()
        .map(validate_train_path_from_raw)
        .collect::<Result<Vec<ValidatedTrainPath>, ValidationError>>()?;

    ValidatedSchedule::try_new(
        id,
        schedule_name,
        note,
        is_archived,
        updated_at,
        validated_train_paths,
    )
}
fn validate_train_path_from_raw(
    raw_train_path: RawTrainPath,
) -> Result<ValidatedTrainPath, ValidationError> {
    let RawTrainPath {
        id,
        train_path_name,
        type_name,
        updated_at,
        timeline_elements,
    } = raw_train_path;

    let validated_timeline_elements = timeline_elements
        .into_iter()
        .map(validate_timeline_element_from_raw)
        .collect::<Result<Vec<ValidatedTimelineElement>, ValidationError>>()?;

    ValidatedTrainPath::try_new(
        id,
        train_path_name,
        type_name,
        updated_at,
        validated_timeline_elements,
    )
}

fn validate_timeline_element_from_raw(
    raw_element: RawTimelineElement,
) -> Result<ValidatedTimelineElement, ValidationError> {
    let validated = match raw_element {
        RawTimelineElement::Segment(s) => {
            let validated_segment = validate_segment_from_raw(s)?;
            ValidatedTimelineElement::Segment(validated_segment)
        }
        RawTimelineElement::Buffer(b) => {
            let validated_buffer = validate_buffer_from_raw(b)?;
            ValidatedTimelineElement::Buffer(validated_buffer)
        }
    };
    Ok(validated)
}

fn validate_segment_from_raw(raw_segment: RawSegment) -> Result<ValidatedSegment, ValidationError> {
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
        .map(validate_task_from_raw) // mapには直接関数を記述することもできる！ただ、Fn,FnOnceとかの違いは意識してね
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
fn validate_buffer_from_raw(raw_buffer: RawBuffer) -> Result<ValidatedBuffer, ValidationError> {
    let RawBuffer {
        id,
        buffer_name,
        planned_start_time,
        planned_end_time,
    } = raw_buffer;

    let time_range = TimeRange::new(planned_start_time, planned_end_time)?;

    Ok(ValidatedBuffer::new(id, buffer_name, time_range))
}
fn validate_task_from_raw(raw_task: RawTask) -> Result<ValidatedTask, ValidationError> {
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

#[cfg(test)]
mod test {
    use super::*;
    use crate::models::common::{SegmentStatus, TaskStatus, TypeName};
    use chrono::{DateTime, Duration, TimeZone, Utc};
    use uuid::Uuid;

    // --- ヘルパー関数群：テストのノイズを減らす ---
    fn base_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 26, 9, 0, 0).unwrap()
    }

    fn mock_raw_task(title: &str) -> RawTask {
        RawTask {
            id: Uuid::new_v4(),
            title: title.to_string(),
            note: None,
            task_status: TaskStatus::Pending,
            category_tag: None,
            updated_at: Some(Utc::now()),
        }
    }

    fn mock_raw_segment(name: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> RawSegment {
        RawSegment {
            id: Uuid::new_v4(),
            segment_name: name.to_string(),
            note: None,
            planned_start_time: start,
            planned_end_time: end,
            actual_start_time: None,
            actual_end_time: None,
            delay_reason: None,
            segment_status: SegmentStatus::Pending,
            updated_at: Some(Utc::now()),
            tasks: vec![mock_raw_task("Task 1")],
        }
    }

    // --- テストケース ---

    #[test]
    fn test_successful_schedule_validation() {
        let t1 = base_time();
        let t2 = t1 + Duration::minutes(30);
        let t3 = t2 + Duration::minutes(30);

        // 正常系：2つのセグメントが連続している
        let raw_train_path = RawTrainPath {
            id: Uuid::new_v4(),
            train_path_name: "りのさき".to_string(),
            type_name: TypeName::LimitedExpress,
            updated_at: Some(Utc::now()),
            timeline_elements: vec![
                RawTimelineElement::Segment(mock_raw_segment("運番1", t1, t2)),
                RawTimelineElement::Segment(mock_raw_segment("運番2", t2, t3)),
            ],
        };

        let raw_schedule = RawSchedule {
            id: Uuid::new_v4(),
            schedule_name: "テストダイヤ".to_string(),
            note: None,
            is_archived: false,
            updated_at: Some(Utc::now()),
            train_paths: vec![raw_train_path],
        };

        let result = validate_schedule_from_raw(raw_schedule);
        assert!(
            result.is_ok(),
            "正しいスケジュールがバリデーションエラーになりました: {:?}",
            result.err()
        );
    }

    #[test]
    fn test_error_on_overlapping_segments() {
        let t1 = base_time();
        let t2 = t1 + Duration::minutes(30);
        let t_overlap = t2 - Duration::seconds(1); // 1秒重なる

        let raw_train_path = RawTrainPath {
            id: Uuid::new_v4(),
            train_path_name: "エラー候補".to_string(),
            type_name: TypeName::LimitedExpress,
            updated_at: Some(Utc::now()),
            timeline_elements: vec![
                RawTimelineElement::Segment(mock_raw_segment("運番1", t1, t2)),
                RawTimelineElement::Segment(mock_raw_segment(
                    "運番2",
                    t_overlap,
                    t2 + Duration::minutes(30),
                )),
            ],
        };

        let raw_schedule = RawSchedule {
            id: Uuid::new_v4(),
            schedule_name: "重複ダイヤ".to_string(),
            note: None,
            is_archived: false,
            updated_at: Some(Utc::now()),
            train_paths: vec![raw_train_path],
        };

        let result = validate_schedule_from_raw(raw_schedule);

        // エラーになることを期待し、かつエラーの種類が正しいか（NotConsistentTrainPath等）を確認するのが理想
        assert!(result.is_err(), "時間の重複が検出されませんでした");
    }
}
