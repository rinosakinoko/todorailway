use chrono::{TimeZone, Utc};
use todorailway_core::test_fixture::raw::schedule_2path_each_1elem_set_2tasks_each_seg;

use crate::{RuntimeSpawner, engine_old::Session};

fn base_time() -> chrono::DateTime<chrono::Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

#[derive(Clone)]
struct TestRuntime;
impl RuntimeSpawner for TestRuntime {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        tokio::spawn(future);
    }
}

#[tokio::test]
async fn test_session_creation() {
    let schedule = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let first_elem_id = schedule.train_paths[0].timeline_elements[0].id();
    let runtime = TestRuntime;
    let session = Session::new_dispatch(schedule, runtime).unwrap();
    let Session::Dispatch(handler) = session else {
        panic!("Sessionの型がDispatchではありません。");
    };
    let result = handler.start(Utc::now()).await.unwrap();
    assert!(result.is_ok())
}
