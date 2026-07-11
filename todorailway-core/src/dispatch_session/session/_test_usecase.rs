use chrono::{DateTime, Duration, TimeZone, Utc};

use crate::{
    dispatch_session::{dto::CorePersistOp, CoreDispatchSession},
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

// 現状、以下のテストは、dispatcherの状態遷移の正しさを証明するテストで賄えているので、最悪なくてもいい。
// ここで確認スべきは、状態遷移のあとに、しっかり意図した通りの返り値を返しているかを確認するべきだよ！！と、言いたいところだけど、dispatcherの返り値をview二変換したものを返すだけなので、それも不要かな。全部dispatcherのstatus_testで確認できているのが現状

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
