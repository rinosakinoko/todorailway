use chrono::{TimeZone, Utc};
use todorailway_core::test_fixture::raw::schedule_2path_each_1elem_set_2tasks_each_seg;

use crate::engine::{Runtime, Session};

fn base_time() -> chrono::DateTime<chrono::Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

struct TestRuntime;
impl Runtime for TestRuntime {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        tokio::spawn(future);
    }
}

#[tokio::test]
async fn test_session_creation() {
    let schedule = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let runtime = TestRuntime;
    assert!(Session::new_dispatch(schedule, runtime).is_ok());
}
