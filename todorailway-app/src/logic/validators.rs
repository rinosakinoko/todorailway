use todorailway_contracts::{
    ApiError, RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath,
};
use todorailway_core::{
    id::ScheduleKey,
    validated::{
        ValidatedBuffer, ValidatedSchedule, ValidatedSegment, ValidatedTask, ValidatedTimeManager,
        ValidatedTimeRange, ValidatedTimelineElement, ValidatedTrainPath,
    },
};

use crate::error::core_to_api;

pub fn validate_schedule_from_json(json_str: &str) -> Result<ValidatedSchedule, ApiError> {
    let raw: RawSchedule = serde_json::from_str(json_str).map_err(|e| ApiError::InvalidInput {
        message: "JSONの形式が不正です。".to_string(),
        details: Some(e.to_string()),
    })?;
    validate_schedule_from_raw(raw)
}

// 学習メモ: 責任の分散を意識して、各関数、スコープ内のコードの量を小さく保とう！
// 学習メモ: 意味が違うものは、コードが似ていても分けるべき。無闇矢鱈に共通化しないこと！
pub fn validate_schedule_from_raw(raw: RawSchedule) -> Result<ValidatedSchedule, ApiError> {
    let RawSchedule {
        id,
        name,
        note,
        is_archived,
        updated_at,
        train_paths,
        tasks,
    } = raw;

    let validated_train_paths = train_paths
        .into_iter()
        .map(validate_train_path_from_raw)
        .collect::<Result<Vec<ValidatedTrainPath>, ApiError>>()?;

    let validated_tasks = tasks
        .into_iter()
        .map(validate_task_from_raw)
        .collect::<Result<Vec<ValidatedTask>, ApiError>>()?;

    let validated_schedule = ValidatedSchedule::try_new(
        ScheduleKey::from_raw_parts(id, 1), // 1 は仮
        name,
        note,
        is_archived,
        updated_at,
        validated_train_paths,
        validated_tasks,
    )
    .map_err(core_to_api)?;

    Ok(validated_schedule)
}
pub fn validate_train_path_from_raw(
    raw_train_path: RawTrainPath,
) -> Result<ValidatedTrainPath, ApiError> {
    let RawTrainPath {
        id,
        name,
        train_type,
        updated_at,
        timeline_elements,
    } = raw_train_path;

    let validated_timeline_elements = timeline_elements
        .into_iter()
        .map(validate_timeline_element_from_raw)
        .collect::<Result<Vec<ValidatedTimelineElement>, ApiError>>()?;

    ValidatedTrainPath::try_new(
        id,
        name,
        train_type,
        updated_at,
        validated_timeline_elements,
    )
    .map_err(core_to_api)
}

pub fn validate_timeline_element_from_raw(
    raw_element: RawTimelineElement,
) -> Result<ValidatedTimelineElement, ApiError> {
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

pub fn validate_segment_from_raw(raw_segment: RawSegment) -> Result<ValidatedSegment, ApiError> {
    let RawSegment {
        id,
        name,
        note,
        planned_start_time,
        planned_end_time,
        actual_start_time,
        actual_end_time,
        delay_reason,

        updated_at,
    } = raw_segment;

    let planned =
        ValidatedTimeRange::new(planned_start_time, planned_end_time).map_err(core_to_api)?;

    let actual = if let (Some(start), Some(end)) = (actual_start_time, actual_end_time) {
        Some(ValidatedTimeRange::new(start, end).map_err(core_to_api)?)
    } else {
        None
    };

    let time_manager = ValidatedTimeManager::new(planned, actual, delay_reason);

    Ok(ValidatedSegment::new(
        id,
        name,
        note,
        time_manager,
        updated_at,
    ))
}
pub fn validate_buffer_from_raw(raw_buffer: RawBuffer) -> Result<ValidatedBuffer, ApiError> {
    let RawBuffer {
        id,
        name,
        planned_start_time,
        planned_end_time,
    } = raw_buffer;

    let time_range =
        ValidatedTimeRange::new(planned_start_time, planned_end_time).map_err(core_to_api)?;

    Ok(ValidatedBuffer::new(id, name, time_range))
}
pub fn validate_task_from_raw(raw_task: RawTask) -> Result<ValidatedTask, ApiError> {
    let RawTask {
        id,
        title,
        note,
        task_status,
        category_tag,
        updated_at,
        segment_id,
    } = raw_task;

    Ok(ValidatedTask::new(
        id,
        title,
        note,
        segment_id,
        task_status,
        category_tag,
        updated_at,
    ))
}

#[cfg(test)]
mod test {
    use super::*;
    use chrono::{DateTime, Duration, TimeZone, Utc};
    use todorailway_types::TrainType;
    use uuid::Uuid;

    // --- ヘルパー関数群：テストのノイズを減らす ---
    fn base_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 26, 9, 0, 0).unwrap()
    }

    fn mock_raw_segment(name: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> RawSegment {
        RawSegment {
            id: Uuid::new_v4(),
            name: name.to_string(),
            note: None,
            planned_start_time: start,
            planned_end_time: end,
            actual_start_time: None,
            actual_end_time: None,
            delay_reason: None,
            updated_at: Some(Utc::now()),
        }
    }

    fn mock_raw_buffer(name: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> RawBuffer {
        RawBuffer {
            id: Uuid::new_v4(),
            name: Some(name.to_string()),
            planned_start_time: start,
            planned_end_time: end,
        }
    }

    // --- テストケース ---

    #[test]
    fn test_successful_schedule_validation() {
        let t1 = base_time();
        let t2 = t1 + Duration::minutes(30);
        let t3 = t2 + Duration::minutes(10);
        let t4 = t3 + Duration::minutes(30);

        let raw_train_path = RawTrainPath {
            id: Uuid::new_v4(),
            name: "りのさき".to_string(),
            train_type: TrainType::LimitedExpress,
            updated_at: Some(Utc::now()),
            timeline_elements: vec![
                RawTimelineElement::Segment(mock_raw_segment("運番1", t1, t2)),
                RawTimelineElement::Buffer(mock_raw_buffer("運番2", t2, t3)),
                RawTimelineElement::Segment(mock_raw_segment("運番3", t3, t4)),
            ],
        };

        let raw_schedule = RawSchedule {
            id: Uuid::new_v4(),
            name: "テストダイヤ".to_string(),
            note: None,
            is_archived: false,
            updated_at: Some(Utc::now()),
            train_paths: vec![raw_train_path],
            tasks: Vec::<RawTask>::new(),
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
            name: "エラー候補".to_string(),
            train_type: TrainType::LimitedExpress,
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
            name: "重複ダイヤ".to_string(),
            note: None,
            is_archived: false,
            updated_at: Some(Utc::now()),
            train_paths: vec![raw_train_path],
            tasks: Vec::<RawTask>::new(),
        };

        let result = validate_schedule_from_raw(raw_schedule);

        // エラーになることを期待し、かつエラーの種類が正しいか（NotConsistentTrainPath等）を確認するのが理想
        assert!(result.is_err(), "時間の重複が検出されませんでした");
    }
}
