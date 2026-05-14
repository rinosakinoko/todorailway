
use crate::models::{
    id::{ScheduleId, ScheduleVersionId, TimelineElementId},
    raw::{RawBuffer, RawSegment, RawTask, RawTimelineElement, RawTrainPath},
};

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
        id: TimelineElementId::new(Uuid::new_v4()),
        name: name.to_string(),
        note: None,
        start_time: start,
        end_time: end,
        updated_at: Some(Utc::now()),
    }
}

fn mock_raw_buffer(name: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> RawBuffer {
    RawBuffer {
        id: TimelineElementId::new(Uuid::new_v4()),
        name: Some(name.to_string()),
        start_time: start,
        end_time: end,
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
        id: TrainPathId::new(Uuid::new_v4()),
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
        id: ScheduleId::new(Uuid::new_v4()),
        version: ScheduleVersionId::new(1),
        name: "テストダイヤ".to_string(),
        note: None,
        is_archived: false,
        updated_at: Some(Utc::now()),
        train_paths: vec![raw_train_path],
        tasks: Vec::<RawTask>::new(),
    };

    let result = ValidatedSchedule::try_from(raw_schedule);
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
        id: TrainPathId::new(Uuid::new_v4()),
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
        id: ScheduleId::new(Uuid::new_v4()),
        version: ScheduleVersionId::new(1),
        name: "重複ダイヤ".to_string(),
        note: None,
        is_archived: false,
        updated_at: Some(Utc::now()),
        train_paths: vec![raw_train_path],
        tasks: Vec::<RawTask>::new(),
    };

    let result = ValidatedSchedule::try_from(raw_schedule);

    // エラーになることを期待し、かつエラーの種類が正しいか（NotConsistentTrainPath等）を確認するのが理想
    assert!(result.is_err(), "時間の重複が検出されませんでした");
}
