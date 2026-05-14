use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        dto::{ActualData, DispatcherSnapshot},
        train_dispatcher::status::DispatcherInternalStatus,
        CoreDispatchSession,
    },
    error::{ScheduleError, SessionError},
    models::{ValidatedSchedule, ValidatedTimeRange},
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

fn snapshot_with_wrong_key(snapshot: DispatcherSnapshot) -> DispatcherSnapshot {
    let status = match snapshot {
        DispatcherSnapshot::BeforeDepature { prev_path_id, .. } => {
            DispatcherInternalStatus::BeforeDepature { prev_path_id }
        }
        DispatcherSnapshot::Running {
            path_id,
            elem_id,
            elem_start,
            ..
        } => DispatcherInternalStatus::Running {
            path_id,
            elem_id,
            elem_start,
        },
        DispatcherSnapshot::Finished { .. } => DispatcherInternalStatus::Finished,
    };

    let key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);
    DispatcherSnapshot::from(key, status)
}

fn actual_with_wrong_key(actual: ActualData) -> ActualData {
    let key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);
    let mut wrong_actual = ActualData::new(key);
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
    let (schedule, snapshot, actual) =
        triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_snapshot = snapshot_with_wrong_key(snapshot);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        wrong_snapshot,
        actual.clone(),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::SessionError(SessionError::InconsistentScheduleKey { .. })
    ));
}
#[test]
fn inconsistent_schedule_key_in_actual_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, actual) =
        triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_actual = actual_with_wrong_key(actual);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        snapshot,
        wrong_actual,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::SessionError(SessionError::InconsistentScheduleKey { .. })
    ));
}

#[test]
fn inconsistent_schedule_key_in_both_snapshot_and_actual_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, actual) =
        triplet_after(raw, |session| session.start(chrono::Utc::now()));
    let wrong_snapshot = snapshot_with_wrong_key(snapshot);
    let wrong_actual = actual_with_wrong_key(actual);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        wrong_snapshot,
        wrong_actual,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::SessionError(SessionError::InconsistentScheduleKey { .. })
    ));
}

#[test]
fn consistent_schedule_key_restore_succeeds() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, actual) =
        triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let session = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        snapshot,
        actual,
    );
    assert!(session.is_ok());
}

fn snapshot_with_wrong_prev_path_id_at_before_depature(
    snapshot: DispatcherSnapshot,
) -> DispatcherSnapshot {
    let status = match snapshot {
        DispatcherSnapshot::BeforeDepature { .. } => DispatcherInternalStatus::BeforeDepature {
            prev_path_id: Some(TrainPathId::new(Uuid::new_v4())),
        },
        _ => panic!("snapshotの状態がBeforeDepatureではありません。"),
    };

    DispatcherSnapshot::from(*snapshot.schedule_key(), status)
}
fn snapshot_with_wrong_path_id_at_running(snapshot: DispatcherSnapshot) -> DispatcherSnapshot {
    let status = match snapshot {
        DispatcherSnapshot::Running {
            elem_id,
            elem_start,
            ..
        } => DispatcherInternalStatus::Running {
            path_id: TrainPathId::new(Uuid::new_v4()),
            elem_id,
            elem_start,
        },
        _ => panic!("snapshotの状態がBeforeDepatureではありません。"),
    };

    DispatcherSnapshot::from(*snapshot.schedule_key(), status)
}
fn snapshot_with_wrong_elem_id_at_running(snapshot: DispatcherSnapshot) -> DispatcherSnapshot {
    let status = match snapshot {
        DispatcherSnapshot::Running {
            path_id,
            elem_start,
            ..
        } => DispatcherInternalStatus::Running {
            path_id,
            elem_id: TimelineElementId::new(Uuid::new_v4()),
            elem_start,
        },
        _ => panic!("snapshotの状態がBeforeDepatureではありません。"),
    };

    DispatcherSnapshot::from(*snapshot.schedule_key(), status)
}

fn actual_with_wrong_task_id(actual: &mut ActualData) {
    actual.upsert_task_completed_at(TaskId::new(Uuid::new_v4()), Utc::now());
}

fn actual_with_wrong_elem_id(actual: &mut ActualData) {
    actual.upsert_timeline_element_actual(
        TimelineElementId::new(Uuid::new_v4()),
        ValidatedTimeRange::new(Utc::now(), Utc::now() + Duration::minutes(5)).unwrap(),
    );
}

#[test]
fn inconsistent_prev_path_id_in_snapshot_at_before_depature_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, actual) = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now())?; // 最初のbufへ
        session.next(chrono::Utc::now()) // 次のpathのbeforeDepatureへ
    });

    let wrong_snapshot = snapshot_with_wrong_prev_path_id_at_before_depature(snapshot);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        wrong_snapshot,
        actual.clone(),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::ScheduleError(ScheduleError::TrainPathNotFound { .. })
    ));
}

#[test]
fn inconsistent_path_id_in_snapshot_at_running_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, actual) =
        triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_snapshot = snapshot_with_wrong_path_id_at_running(snapshot);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        wrong_snapshot,
        actual.clone(),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::ScheduleError(ScheduleError::TrainPathNotFound { .. })
    ));
}

#[test]
fn inconsistent_elem_id_in_snapshot_at_running_restore_fail() {
    let raw = schedule_1path_2elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, actual) =
        triplet_after(raw, |session| session.start(chrono::Utc::now()));

    let wrong_snapshot = snapshot_with_wrong_elem_id_at_running(snapshot);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        wrong_snapshot,
        actual.clone(),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::ScheduleError(ScheduleError::TimelineElementNotFound { .. })
    ));
}

#[test]
fn inconsistent_task_id_in_actual_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, mut actual) = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now())?; // 最初のbufへ
        session.next(chrono::Utc::now()) // 次のpathのbeforeDepatureへ
    });
    actual_with_wrong_task_id(&mut actual);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        snapshot,
        actual,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::ScheduleError(ScheduleError::TaskNotFound { .. })
    ));
}

#[test]
fn inconsistent_elem_id_in_actual_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let (schedule, snapshot, mut actual) = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now())?; // 最初のbufへ
        session.next(chrono::Utc::now()) // 次のpathのbeforeDepatureへ
    });

    actual_with_wrong_elem_id(&mut actual);

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        snapshot,
        actual,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::ScheduleError(ScheduleError::TimelineElementNotFound { .. })
    ));
}

#[test]
fn already_finished_elem_id_in_snapshot_restore_fail() {
    let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
    let (schedule, mut snapshot, actual) = triplet_after(raw, |session| {
        session.start(chrono::Utc::now())?; // 最初のsegへ
        session.next(chrono::Utc::now()) // 最初のbufへ
    });

    let finished_elem_id = actual.timeline_elements().next().unwrap().0;

    snapshot = match snapshot {
        DispatcherSnapshot::Running {
            path_id,
            elem_id: _,
            elem_start,
            ..
        } => DispatcherSnapshot::from(
            *snapshot.schedule_key(),
            DispatcherInternalStatus::Running {
                path_id,
                elem_id: *finished_elem_id,
                elem_start,
            },
        ),
        _ => panic!("snapshotの状態がRunningではありません。"),
    };

    let err = CoreDispatchSession::restore(
        ValidatedSchedule::try_from(schedule).unwrap(),
        snapshot,
        actual,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        CoreError::SessionError(SessionError::InconsistentSnapshotAndActual { .. })
    ));
}
