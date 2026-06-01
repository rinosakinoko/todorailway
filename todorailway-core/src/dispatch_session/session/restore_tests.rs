use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        dto::{CoreActualData, CoreDispatcherSnapshot},
        error::BrokenRestoreTripletError,
        train_dispatcher::status::DispatcherInternalStatus,
        CoreDispatchSession, DispatchError,
    },
    models::ValidatedTimeRange,
    test_fixture::{
        disp_session_triplet::triplet_after,
        raw::{
            schedule_1path_2elem_set_2tasks_each_seg, schedule_2path_each_1elem_set_2tasks_each_seg,
        },
    },
    CoreError,
};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

fn base_time() -> DateTime<Utc> {
    Utc::now()
}

fn snapshot_with_wrong_key(snapshot: CoreDispatcherSnapshot) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::BeforeDeparture { prev_path_id, .. } => {
            DispatcherInternalStatus::BeforeDeparture { prev_path_id }
        }
        CoreDispatcherSnapshot::Running {
            path_id,
            elem_id,
            elem_start,
            ..
        } => DispatcherInternalStatus::Running {
            path_id,
            elem_id,
            elem_start,
        },
        CoreDispatcherSnapshot::Finished { .. } => DispatcherInternalStatus::Finished,
    };

    let key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);
    CoreDispatcherSnapshot::from(key, status)
}

fn actual_with_wrong_key(actual: CoreActualData) -> CoreActualData {
    let key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);
    let mut wrong_actual = CoreActualData::new(key);
    actual
        .tasks_completed_at()
        .for_each(|t| wrong_actual.upsert_task_completed_at(*t.0, *t.1));
    actual
        .timeline_elements()
        .for_each(|e| wrong_actual.upsert_timeline_element_actual(*e.0, *e.1));
    wrong_actual
}

#[test]
fn inconsistent_schedule_key_in_snapshot_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_snapshot = snapshot_with_wrong_key(triplet.snapshot);
    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::InconsistentScheduleKey { .. }
        ))
    ));
}
#[test]
fn inconsistent_schedule_key_in_actual_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_actual = actual_with_wrong_key(triplet.actual);
    triplet.actual = wrong_actual;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::InconsistentScheduleKey { .. }
        ))
    ));
}

#[test]
fn inconsistent_schedule_key_in_both_snapshot_and_actual_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| session.start(chrono::Utc::now()));
    let wrong_snapshot = snapshot_with_wrong_key(triplet.snapshot);
    let wrong_actual = actual_with_wrong_key(triplet.actual);

    triplet.snapshot = wrong_snapshot;
    triplet.actual = wrong_actual;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::InconsistentScheduleKey { .. }
        ))
    ));
}

#[test]
fn consistent_schedule_key_restore_succeeds() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let triplet = triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let session = CoreDispatchSession::restore(triplet);
    assert!(session.is_ok());
}

fn snapshot_with_wrong_prev_path_id_at_before_depature(
    snapshot: CoreDispatcherSnapshot,
) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::BeforeDeparture { .. } => {
            DispatcherInternalStatus::BeforeDeparture {
                prev_path_id: Some(TrainPathId::new(Uuid::new_v4())),
            }
        }
        _ => panic!("snapshotの状態がBeforeDepartureではありません。"),
    };

    CoreDispatcherSnapshot::from(*snapshot.schedule_key(), status)
}
fn snapshot_with_wrong_path_id_at_running(
    snapshot: CoreDispatcherSnapshot,
) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::Running {
            elem_id,
            elem_start,
            ..
        } => DispatcherInternalStatus::Running {
            path_id: TrainPathId::new(Uuid::new_v4()),
            elem_id,
            elem_start,
        },
        _ => panic!("snapshotの状態がBeforeDepartureではありません。"),
    };

    CoreDispatcherSnapshot::from(*snapshot.schedule_key(), status)
}
fn snapshot_with_wrong_elem_id_at_running(
    snapshot: CoreDispatcherSnapshot,
) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::Running {
            path_id,
            elem_start,
            ..
        } => DispatcherInternalStatus::Running {
            path_id,
            elem_id: TimelineElementId::new(Uuid::new_v4()),
            elem_start,
        },
        _ => panic!("snapshotの状態がBeforeDepartureではありません。"),
    };

    CoreDispatcherSnapshot::from(*snapshot.schedule_key(), status)
}

fn actual_with_wrong_task_id(actual: &mut CoreActualData) {
    actual.upsert_task_completed_at(TaskId::new(Uuid::new_v4()), Utc::now());
}

fn actual_with_wrong_elem_id(actual: &mut CoreActualData) {
    actual.upsert_timeline_element_actual(
        TimelineElementId::new(Uuid::new_v4()),
        ValidatedTimeRange::new(Utc::now(), Utc::now() + Duration::minutes(5)).unwrap(),
    );
}

#[test]
fn inconsistent_prev_path_id_in_snapshot_at_before_depature_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now())?; // 最初のbufへ
        session.next(chrono::Utc::now()) // 次のpathのbeforeDepartureへ
    });

    let wrong_snapshot = snapshot_with_wrong_prev_path_id_at_before_depature(triplet.snapshot);

    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::SnapshotHasBrokenTrainPathIdRef { .. }
        ))
    ));
}

#[test]
fn inconsistent_path_id_in_snapshot_at_running_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_snapshot = snapshot_with_wrong_path_id_at_running(triplet.snapshot);
    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::SnapshotHasBrokenTrainPathIdRef { .. }
        ))
    ));
}

#[test]
fn inconsistent_elem_id_in_snapshot_at_running_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| session.start(chrono::Utc::now()));
    let wrong_snapshot = snapshot_with_wrong_elem_id_at_running(triplet.snapshot);
    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::SnapshotHasBrokenTimelineElementIdRef { .. }
        ))
    ));
}

#[test]
fn inconsistent_task_id_in_actual_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now())?; // 最初のbufへ
        session.next(chrono::Utc::now()) // 次のpathのbeforeDepartureへ
    });
    actual_with_wrong_task_id(&mut triplet.actual);

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::CoreActualDataHasBrokenTaskIdRef { .. }
        ))
    ));
}

#[test]
fn inconsistent_elem_id_in_actual_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now())?; // 最初のbufへ
        session.next(chrono::Utc::now()) // 次のpathのbeforeDepartureへ
    });

    actual_with_wrong_elem_id(&mut triplet.actual);

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::CoreActualDataHasBrokenTimelineElementIdRef { .. }
        ))
    ));
}

#[test]
fn already_finished_elem_id_in_snapshot_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let mut triplet = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now()) // 最初のbufへ
    });

    let finished_elem_id = triplet.actual.timeline_elements().next().unwrap().0;

    triplet.snapshot = match triplet.snapshot {
        CoreDispatcherSnapshot::Running {
            path_id,
            elem_id: _,
            elem_start,
            ..
        } => CoreDispatcherSnapshot::from(
            *triplet.snapshot.schedule_key(),
            DispatcherInternalStatus::Running {
                path_id,
                elem_id: *finished_elem_id,
                elem_start,
            },
        ),
        _ => panic!("snapshotの状態がRunningではありません。"),
    };

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(
        err,
        CoreError::DispatchError(DispatchError::BrokenRestoreTripletError(
            BrokenRestoreTripletError::SnapshotHasAlreadyFinishedTimelineElement { .. }
        ))
    ));
}
