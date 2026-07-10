use chrono::{DateTime, Duration, TimeZone, Utc};

use crate::{
    dispatch_session::{dto::CorePersistOp, CoreDispatchError, CoreDispatchSession},
    test_fixture::set_up_schedule,
};
fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}
fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
    base_time() + Duration::minutes(minutes)
}
fn setup_session() -> CoreDispatchSession {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    match CoreDispatchSession::new(schedule) {
        Ok(s) => s,
        Err(e) => {
            panic!("failed to setup session: {:?}", e);
        }
    }
}

#[test]
fn progress_after_new_succeeds() {
    // given
    let mut session = setup_session();

    // when
    let (_, req) = session.progress(base_time()).unwrap();

    // then
    // progress後のreqはsnapshotの保存が1件含まれるのみ。
    assert_eq!(req.ops().len(), 1);
    assert!(matches!(
        req.ops().first(),
        Some(CorePersistOp::InsertCoreDispatcherSnapshot(_))
    ));
}

#[test]
fn progress_after_progress_succeeds() {
    // given
    let mut session = setup_session();
    let _ = session.progress(base_time_plus_minutes(10)).unwrap();

    // when
    let (_, req) = session.progress(base_time_plus_minutes(20)).unwrap();

    // then
    // progress後のreqはsnapshotの保存と、直前のtimelineElementのactualの保存が合計2件含まれる。順不同
    assert_eq!(req.ops().len(), 2);
    assert!(req
        .ops()
        .iter()
        .any(|op| matches!(op, CorePersistOp::InsertCoreDispatcherSnapshot(_))));
    assert!(req
        .ops()
        .iter()
        .any(|op| { matches!(op, CorePersistOp::UpsertTimelineElementActual { .. }) }));
}

#[test]
fn double_progress_after_new_fail() {
    let mut session = setup_session();
    let _ = session.progress(base_time()).unwrap();
    let err = session.progress(base_time()).unwrap_err();

    assert!(matches!(err, CoreDispatchError::InvalidOperation(_)));
}

#[test]
fn progress_after_new_fail() {
    let mut session = setup_session();
    let err = session.progress(Utc::now()).unwrap_err();

    assert!(matches!(err, CoreDispatchError::InvalidOperation(_)));
}
