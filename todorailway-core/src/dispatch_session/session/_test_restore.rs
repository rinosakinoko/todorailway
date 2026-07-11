use chrono::{DateTime, Duration, TimeZone, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        dto::{CoreActualData, CoreDispatcherSnapshot},
        train_dispatcher::status::DispatcherInternalStatus,
        CoreDispatchError, CoreDispatchSession,
    },
    test_fixture::{disp_session_triplet::triplet_after, set_up_schedule},
};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}
fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
    base_time() + Duration::minutes(minutes)
}
fn snapshot_with_wrong_key(snapshot: CoreDispatcherSnapshot) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::BeforeDeparture {
            prev_path_id,
            next_path_id,
            ..
        } => DispatcherInternalStatus::BeforeDeparture {
            prev_path_id,
            next_path_id,
        },
        CoreDispatcherSnapshot::SegmentRunning {
            path_id,
            elem_id,
            started_at,
            ..
        } => DispatcherInternalStatus::SegmentRunning {
            path_id,
            elem_id,
            started_at,
        },
        CoreDispatcherSnapshot::BufferRunning {
            path_id,
            elem_id,
            segment_started_at,
            started_at,
            ..
        } => DispatcherInternalStatus::BufferRunning {
            path_id,
            elem_id,
            segment_started_at,
            started_at,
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
    actual.timeline_elements().for_each(|e| {
        wrong_actual.upsert_timeline_element_actual(
            *e.0,
            e.1.segment_started_at,
            e.1.buffer_started_at,
            e.1.ended_at,
        )
    });
    wrong_actual
}

#[test]
fn inconsistent_schedule_key_in_snapshot_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });

    let wrong_snapshot = snapshot_with_wrong_key(triplet.snapshot);
    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}
#[test]
fn inconsistent_schedule_key_in_actual_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });

    let wrong_actual = actual_with_wrong_key(triplet.actual);
    triplet.actual = wrong_actual;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn inconsistent_schedule_key_in_both_snapshot_and_actual_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });
    let wrong_snapshot = snapshot_with_wrong_key(triplet.snapshot);
    let wrong_actual = actual_with_wrong_key(triplet.actual);

    triplet.snapshot = wrong_snapshot;
    triplet.actual = wrong_actual;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn consistent_schedule_key_restore_succeeds() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });

    let session = CoreDispatchSession::restore(triplet);
    assert!(session.is_ok());
}

fn snapshot_with_wrong_prev_path_id_at_before_depature(
    snapshot: CoreDispatcherSnapshot,
) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::BeforeDeparture { next_path_id, .. } => {
            DispatcherInternalStatus::BeforeDeparture {
                prev_path_id: Some(TrainPathId::new_v4()),
                next_path_id,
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
        CoreDispatcherSnapshot::SegmentRunning {
            elem_id,
            started_at,
            ..
        } => DispatcherInternalStatus::SegmentRunning {
            path_id: TrainPathId::new_v4(),
            elem_id,
            started_at,
        },
        _ => panic!("snapshotの状態がBeforeDepartureではありません。"),
    };

    CoreDispatcherSnapshot::from(*snapshot.schedule_key(), status)
}
fn snapshot_with_wrong_elem_id_at_running(
    snapshot: CoreDispatcherSnapshot,
) -> CoreDispatcherSnapshot {
    let status = match snapshot {
        CoreDispatcherSnapshot::SegmentRunning {
            path_id,
            started_at,
            ..
        } => DispatcherInternalStatus::SegmentRunning {
            path_id,
            elem_id: TimelineElementId::new_v4(),
            started_at,
        },
        _ => panic!("snapshotの状態がBeforeDepartureではありません。"),
    };

    CoreDispatcherSnapshot::from(*snapshot.schedule_key(), status)
}

fn actual_with_wrong_task_id(actual: &mut CoreActualData) {
    actual.upsert_task_completed_at(TaskId::new_v4(), Utc::now());
}

fn actual_with_wrong_elem_id(actual: &mut CoreActualData) {
    actual.upsert_timeline_element_actual(
        TimelineElementId::new_v4(),
        Utc::now(),
        Some(Utc::now() + Duration::seconds(10)),
        None,
    );
}

#[test]
fn inconsistent_prev_path_id_in_snapshot_at_before_depature_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 1, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))?; // 最初のsegへ
        session.progress(base_time_plus_minutes(10))?; // 最初のbufへ
        session.progress(base_time_plus_minutes(15)) // 次のpathのbeforeDepartureへ
    });

    let wrong_snapshot = snapshot_with_wrong_prev_path_id_at_before_depature(triplet.snapshot);

    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn inconsistent_path_id_in_snapshot_at_running_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });

    let wrong_snapshot = snapshot_with_wrong_path_id_at_running(triplet.snapshot);
    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn inconsistent_elem_id_in_snapshot_at_running_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });
    let wrong_snapshot = snapshot_with_wrong_elem_id_at_running(triplet.snapshot);
    triplet.snapshot = wrong_snapshot;

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn inconsistent_task_id_in_actual_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });
    actual_with_wrong_task_id(&mut triplet.actual);

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn inconsistent_elem_id_in_actual_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5)).unwrap();
        session.progress(base_time_plus_minutes(10)) // 次のpathのbeforeDepartureへ
    });

    actual_with_wrong_elem_id(&mut triplet.actual);

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn already_finished_elem_id_in_snapshot_restore_fail() {
    let schedule = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut triplet = triplet_after(schedule, |session| {
        session.progress(base_time_plus_minutes(5))
    });

    let finished_elem_id = triplet.actual.timeline_elements().next().unwrap().0;

    triplet.snapshot = match triplet.snapshot {
        CoreDispatcherSnapshot::SegmentRunning {
            path_id,
            elem_id: _,
            started_at,
            ..
        } => CoreDispatcherSnapshot::from(
            *triplet.snapshot.schedule_key(),
            DispatcherInternalStatus::SegmentRunning {
                path_id,
                elem_id: *finished_elem_id,
                started_at,
            },
        ),
        _ => panic!("snapshotの状態がRunningではありません。"),
    };

    let err = CoreDispatchSession::restore(triplet).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}
