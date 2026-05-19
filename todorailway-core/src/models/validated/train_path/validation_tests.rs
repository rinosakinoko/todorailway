use crate::models::validated::{ValidatedBuffer, ValidatedSegment};
use chrono::{Datelike, TimeZone};
use uuid::Uuid;

use super::*;

#[test]
fn seg_first_succeeds() {
    let result = try_new_path(vec![
        seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        buf_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
        seg_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
        buf_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
    ]);
    assert!(result.is_ok());
}
#[test]
fn buf_first_succeeds() {
    let result = try_new_path(vec![
        buf_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
        buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
        seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
    ]);
    assert!(result.is_ok());
}

#[test]
fn reverse_order_succeeds() {
    // 順番がぐちゃぐちゃでも、format_timeline_elements()の中でソートされるから大丈夫なはず。
    let result_reversed = try_new_path(vec![
        buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
        buf_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
        seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
    ]);
    assert!(&result_reversed.is_ok());

    let result_sorted = try_new_path(vec![
        buf_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
        buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
        seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
    ]);

    result_reversed
        .unwrap()
        .timeline_elements()
        .zip(result_sorted.unwrap().timeline_elements())
        .for_each(|(elem_reversed, elem_sorted)| {
            assert_eq!(
                elem_reversed.time_range().start_and_end(),
                elem_sorted.time_range().start_and_end()
            );
        });
}

#[test]
fn time_lag_between_elements_fails() {
    let result_space_between_elem = try_new_path(vec![
        seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        buf_on_today(utc_today(10, 0, 0), utc_today(10, 30, 0)),
    ]);
    assert!(matches!(
        result_space_between_elem,
        Err(ValidatedModelError::ValidationError(
            ValidationError::NotConsistentTrainPath { .. }
        ))
    ));
}

#[test]
fn next_starts_before_prev_ends_fails() {
    let result_next_starts_before_prev_ends = try_new_path(vec![
        seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        buf_on_today(utc_today(9, 40, 0), utc_today(10, 30, 0)),
    ]);
    assert!(matches!(
        result_next_starts_before_prev_ends,
        Err(ValidatedModelError::ValidationError(
            ValidationError::NotConsistentTrainPath { .. }
        ))
    ));
}

#[test]
fn empty_path_fails() {
    let result = try_new_path(vec![]);
    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::EmptyTrainPath { .. }
        ))
    ));
}

#[test]
fn buffer_needed_fails() {
    let result = try_new_path(vec![
        seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
    ]);
    assert!(matches!(
        result,
        Err(ValidatedModelError::ValidationError(
            ValidationError::BufferNeededBetweenSegments { .. }
        ))
    ));
}

#[test]
fn double_buffer_succeeds() {
    let result = try_new_path(vec![
        seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
        buf_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
        buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
    ]);
    assert!(result.is_ok());
}

// ================
// 以下ヘルパー関数
// ================

fn mock_except_elem() -> (TrainPathId, String, TrainType, Option<DateTime<Utc>>) {
    let id = TrainPathId::new(Uuid::new_v4());
    let name = "test_train_path".to_string();
    let train_type = TrainType::Local;
    let updated_at = None;

    (id, name, train_type, updated_at)
}

fn utc_today(hh: u32, mm: u32, ss: u32) -> DateTime<Utc> {
    let today = Utc::now();
    let (y, m, d) = (today.year(), today.month(), today.day());
    Utc.with_ymd_and_hms(y, m, d, hh, mm, ss).unwrap()
}

fn seg_on_today(start: DateTime<Utc>, end: DateTime<Utc>) -> ValidatedTimelineElement {
    let time_range = ValidatedTimeRange::new(start, end).unwrap();
    ValidatedTimelineElement::Segment(ValidatedSegment::new(
        TimelineElementId::new(Uuid::new_v4()),
        "s1".to_string(),
        None,
        time_range,
        None,
    ))
}

fn buf_on_today(start: DateTime<Utc>, end: DateTime<Utc>) -> ValidatedTimelineElement {
    ValidatedTimelineElement::Buffer(ValidatedBuffer::new(
        TimelineElementId::new(Uuid::new_v4()),
        None,
        ValidatedTimeRange::new(start, end).unwrap(),
    ))
}

fn try_new_path(
    timeline_elements: Vec<ValidatedTimelineElement>,
) -> Result<ValidatedTrainPath, ValidatedModelError> {
    let (id, name, train_type, updated_at) = mock_except_elem();
    ValidatedTrainPath::try_new(id, name, train_type, updated_at, timeline_elements)
}
