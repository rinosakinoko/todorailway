use std::vec;

use chrono::{DateTime, Duration, TimeZone, Utc};
use todorailway_types::TimelineElementId;
use uuid::Uuid;

use crate::{
    models::{
        validated::{error::ValidationError, ValidatedModelError},
        RawTimelineElement, ValidatedSchedule,
    },
    test_fixture::raw::{
        path_25min_seg_5min_buf, schedule_1path_2elem_set_2tasks_each_seg, schedule_from_paths,
    },
};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}
#[test]
fn next_path_starts_before_prev_path_ends_fails() {
    let paths = vec![
        path_25min_seg_5min_buf(base_time()),
        path_25min_seg_5min_buf(base_time() + Duration::minutes(20)),
    ];
    let raw = schedule_from_paths(paths);

    let result = ValidatedSchedule::try_from(raw);

    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::NotConsistentSchedule { .. }
        ))
    ));
}

#[test]
fn next_path_starts_after_prev_path_ends_succeeds() {
    let paths = vec![
        path_25min_seg_5min_buf(base_time()),
        path_25min_seg_5min_buf(base_time() + Duration::minutes(30)),
    ];
    let raw = schedule_from_paths(paths);

    let result = ValidatedSchedule::try_from(raw);

    assert!(result.is_ok());
}

#[test]
fn reverse_order_succeeds() {
    // 順番がぐちゃぐちゃでも、ValidatedSchedule::try_from()の中でソートされるから大丈夫なはず。
    let raw_reversed = schedule_from_paths(vec![
        path_25min_seg_5min_buf(base_time() + Duration::minutes(60)),
        path_25min_seg_5min_buf(base_time()),
        path_25min_seg_5min_buf(base_time() + Duration::minutes(30)),
    ]);
    let result_reversed = ValidatedSchedule::try_from(raw_reversed);

    assert!(result_reversed.is_ok());

    let raw_sorted = schedule_from_paths(vec![
        path_25min_seg_5min_buf(base_time()),
        path_25min_seg_5min_buf(base_time() + Duration::minutes(30)),
        path_25min_seg_5min_buf(base_time() + Duration::minutes(60)),
    ]);
    let result_sorted = ValidatedSchedule::try_from(raw_sorted);
    assert!(result_sorted.is_ok());

    result_reversed
        .unwrap()
        .train_paths()
        .zip(result_sorted.unwrap().train_paths())
        .for_each(|(path_reversed, path_sorted)| {
            assert_eq!(path_reversed.time_range(), path_sorted.time_range());
        });
}

#[test]
fn time_lag_between_paths_succeeds() {
    let paths = vec![
        path_25min_seg_5min_buf(base_time()),
        path_25min_seg_5min_buf(base_time() + Duration::minutes(60)),
    ];
    let raw = schedule_from_paths(paths);

    let result = ValidatedSchedule::try_from(raw);

    assert!(result.is_ok());
}

#[test]
fn empty_path_fails() {
    let raw = schedule_from_paths(vec![]);
    let result = ValidatedSchedule::try_from(raw);
    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::EmptySchedule { .. }
        ))
    ));
}

#[test]
fn too_long_schedule_fails() {
    let mut paths = vec![];

    let hour = 25;

    for h in 0..hour {
        paths.push(path_25min_seg_5min_buf(
            base_time() + Duration::minutes(h * 60),
        ));
        paths.push(path_25min_seg_5min_buf(
            base_time() + Duration::minutes(h * 60 + 30),
        ));
    }

    let raw = schedule_from_paths(paths);
    let result = ValidatedSchedule::try_from(raw);

    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::TooLongSchedule { .. }
        ))
    ));
}

#[test]
fn task_has_invalid_segment_id_fails() {
    let mut raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    raw.tasks.iter_mut().for_each(|t| {
        t.segment_id = Some(TimelineElementId::new(Uuid::new_v4()));
    });
    let result = ValidatedSchedule::try_from(raw);

    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::TaskHasInvalidSegmentId { .. }
        ))
    ));
}

#[test]
fn task_has_buffer_id_fails() {
    let mut schedule = schedule_1path_2elem_set_2tasks_each_seg(base_time());

    let buf_id = schedule
        .train_paths
        .first()
        .unwrap()
        .timeline_elements
        .iter()
        .find(|e| matches!(e, RawTimelineElement::Buffer(_)))
        .unwrap()
        .id();

    schedule.tasks.iter_mut().next().unwrap().segment_id = Some(buf_id);

    let result = ValidatedSchedule::try_from(schedule);

    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::TaskHasInvalidSegmentId { .. }
        ))
    ));
}
