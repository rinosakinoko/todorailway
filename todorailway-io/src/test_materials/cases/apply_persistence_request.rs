use todorailway_types::ScheduleKey;

use crate::{
    DispatchSessionInitData, IoError, IoSchedule, TodorailwayStoreTestExtention,
    test_materials::{
        FullPersistenceRequest, InsertDispatcherSnapshotRequest, IoTestError,
        UpsertTaskCompletionRequest, UpsertTimelineElementActualRequest,
    },
};

pub(crate) async fn persist_snapshot(
    store: &impl TodorailwayStoreTestExtention,
    schedule: IoSchedule,
    req: InsertDispatcherSnapshotRequest,
) -> Result<(), IoTestError> {
    // given
    if ScheduleKey::new(schedule.id, schedule.version) != req.key {
        return Err(IoTestError::PreconditionNotMet {
            details: "schedule and request key mismatch".to_string(),
            source: None,
        });
    };
    store.save_instance_schedule(schedule.clone()).await?;

    // when
    store.apply_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init_latest().await?;
    match result {
        DispatchSessionInitData::Restorable(t) if t.actual.tasks_completed_at.is_empty() && t.actual.timeline_elements.is_empty() => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotのみ保存の場合は、actualが空の復元可能なスケジュールが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub(crate) async fn persist_full(
    store: &impl TodorailwayStoreTestExtention,
    schedule: IoSchedule,
    req: FullPersistenceRequest,
) -> Result<(), IoTestError> {
    // given
    if ScheduleKey::new(schedule.id, schedule.version) != req.key {
        return Err(IoTestError::PreconditionNotMet {
            details: "schedule and request key mismatch".to_string(),
            source: None,
        });
    };
    store.save_instance_schedule(schedule.clone()).await?;

    // when
    store.apply_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init_latest().await?;
    match result {
   DispatchSessionInitData::Restorable(_)=> Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotとactual両方保存の場合は、復元可能なスケジュールが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub(crate) async fn persist_elem_actual(
    store: &impl TodorailwayStoreTestExtention,
    schedule: IoSchedule,
    req: UpsertTimelineElementActualRequest,
) -> Result<(), IoTestError> {
    // given
    if ScheduleKey::new(schedule.id, schedule.version) != req.key {
        return Err(IoTestError::PreconditionNotMet {
            details: "schedule and request key mismatch".to_string(),
            source: None,
        });
    };
    store.save_instance_schedule(schedule.clone()).await?;

    // when
    store.apply_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init_latest().await;
    match result {
        Err(IoError::BrokenDataDetected { .. }) => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotなしでactualのみ保存の場合は、IoError::BrokenDataDetectedエラーが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub(crate) async fn persist_task_actual(
    store: &impl TodorailwayStoreTestExtention,
    schedule: IoSchedule,
    req: UpsertTaskCompletionRequest,
) -> Result<(), IoTestError> {
    // given
    if ScheduleKey::new(schedule.id, schedule.version) != req.key {
        return Err(IoTestError::PreconditionNotMet {
            details: "schedule and request key mismatch".to_string(),
            source: None,
        });
    };
    store.save_instance_schedule(schedule.clone()).await?;

    // when
    store.apply_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init_latest().await;
    match result {
        Err(IoError::BrokenDataDetected { .. }) => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotなしでactualのみ保存の場合は、IoError::BrokenDataDetectedエラーが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}
