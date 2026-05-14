use std::vec;

use chrono::{DateTime, Duration, Utc};

use crate::{
    error::ValidationError,
    models::ValidatedSchedule,
    test_fixture::raw::{path_25min_seg_5min_buf, schedule_from_paths},
    CoreError,
};

fn base_time() -> DateTime<Utc> {
    Utc::now()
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
        Err(CoreError::ValidationError(
            ValidationError::NotConsistentSchedule { .. }
        ))
    ));
}
