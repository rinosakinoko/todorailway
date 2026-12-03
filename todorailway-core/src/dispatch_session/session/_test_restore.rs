use chrono::{DateTime, Duration, TimeZone, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        CoreDispatchError, DispatchSession, ExecutionEvent, ExecutionEventType, ScheduleExecution,
    },
    models::ScheduleMapping,
    test_fixture::{create_execution, set_up_schedule},
};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}
fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
    base_time() + Duration::minutes(minutes)
}

fn execution_with_wrong_key(execution: ScheduleExecution) -> ScheduleExecution {
    let wrong_key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);

    ScheduleExecution::restore(
        execution.id(),
        wrong_key,
        execution.state(),
        execution.events().cloned().collect(),
        execution.started_at(),
        execution.finished_at(),
    )
    .unwrap()
}

#[test]
fn inconsistent_schedule_key_in_actual_restore_fail() {
    let schedule: ScheduleMapping = set_up_schedule(base_time(), 2, 2, 2).into();

    let execution = create_execution(schedule.clone(), |session| {
        session.progress(base_time_plus_minutes(5)).unwrap();
        session.progress(base_time_plus_minutes(5)).unwrap();
        session.progress(base_time_plus_minutes(5))
    });

    let wrong_execution = execution_with_wrong_key(execution);

    let err = DispatchSession::restore(schedule, wrong_execution).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn consistent_schedule_key_restore_succeeds() {
    let schedule: ScheduleMapping = set_up_schedule(base_time(), 2, 2, 2).into();
    let execution = create_execution(schedule.clone(), |session| {
        session.progress(base_time_plus_minutes(5))
    });

    let session = DispatchSession::restore(schedule, execution);
    eprintln!("session: {:?}", session);
    assert!(session.is_ok());
}

fn execution_with_wrong_task_id(execution: &mut ScheduleExecution, min_from_base_time: i64) {
    execution
        .try_add_event(ExecutionEvent::new(
            base_time_plus_minutes(min_from_base_time),
            ExecutionEventType::TaskComplete {
                train_path_id: TrainPathId::new_v4(),
                timeline_element_id: TimelineElementId::new_v4(),
                task_id: TaskId::new_v4(),
            },
        ))
        .unwrap();
}

fn execution_with_wrong_elem_id(execution: &mut ScheduleExecution, min_from_base_time: i64) {
    execution
        .try_add_event(ExecutionEvent::new(
            base_time_plus_minutes(min_from_base_time),
            ExecutionEventType::SegmentStart {
                train_path_id: TrainPathId::new_v4(),
                timeline_element_id: TimelineElementId::new_v4(),
            },
        ))
        .unwrap();
}

#[test]
fn inconsistent_task_id_in_execution_restore_fail() {
    let schedule: ScheduleMapping = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut execution = create_execution(schedule.clone(), |session| {
        session.progress(base_time_plus_minutes(5))
    });
    execution_with_wrong_task_id(&mut execution, 10);

    let err = DispatchSession::restore(schedule, execution).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}

#[test]
fn inconsistent_elem_id_in_execution_restore_fail() {
    let schedule: ScheduleMapping = set_up_schedule(base_time(), 2, 2, 2).into();
    let mut execution = create_execution(schedule.clone(), |session| {
        session.progress(base_time_plus_minutes(5)).unwrap();
        session.progress(base_time_plus_minutes(10))
    });

    execution_with_wrong_elem_id(&mut execution, 15);

    let err = DispatchSession::restore(schedule, execution).unwrap_err();
    assert!(matches!(err, CoreDispatchError::Restore(_)));
}
