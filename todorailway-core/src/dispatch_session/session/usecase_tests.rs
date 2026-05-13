
use chrono::Utc;

use crate::{
    dispatch_session::{dto::PersistOp, CoreDispatchSession},
    error::DispatcherError,
    models::ValidatedSchedule,
    test_fixture::raw::schedule_1path_2elem_set,
    CoreError,
};
fn setup_session() -> CoreDispatchSession {
    let schedule = ValidatedSchedule::try_from(schedule_1path_2elem_set()).unwrap();
    CoreDispatchSession::new(schedule)
}

#[test]
fn start_after_new_succeeds() {
    let mut session = setup_session();
    let (_, req) = session.start(Utc::now()).unwrap();

    // start後のreqはsnapshotの保存が1件含まれるのみ。
    assert_eq!(req.ops().len(), 1);
    assert!(matches!(
        req.ops().first(),
        Some(PersistOp::UpsertDispatcherSnapshot(_))
    ));
}

#[test]
fn next_after_start_succeeds() {
    let mut session = setup_session();
    let _ = session.start(Utc::now()).unwrap();
    let (_, req) = session.next(Utc::now()).unwrap();

    // next後のreqはsnapshotの保存と、直前のtimelineElementのactualの保存が合計2件含まれる。順不同
    assert_eq!(req.ops().len(), 2);
    assert!(req
        .ops()
        .iter()
        .any(|op| matches!(op, PersistOp::UpsertDispatcherSnapshot(_))));
    assert!(req
        .ops()
        .iter()
        .any(|op| { matches!(op, PersistOp::UpsertTimelineElementActual { .. }) }));
}

#[test]
fn double_start_after_new_fail() {
    let mut session = setup_session();
    let _ = session.start(Utc::now()).unwrap();
    let err = session.start(Utc::now()).unwrap_err();

    assert!(matches!(
        err,
        CoreError::DispatcherError(DispatcherError::CommandIsNotSupportedInThisState)
    ));
}

#[test]
fn next_after_new_fail() {
    let mut session = setup_session();
    let err = session.next(Utc::now()).unwrap_err();

    assert!(matches!(
        err,
        CoreError::DispatcherError(DispatcherError::CommandIsNotSupportedInThisState)
    ));
}
