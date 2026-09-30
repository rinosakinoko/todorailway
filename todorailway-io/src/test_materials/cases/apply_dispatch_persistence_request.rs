use crate::{
    DispatchSessionInitData, TodorailwayStore,
    error::IoErrorKind,
    test_materials::{IoTestError, TestDataFactory, save_schedule},
};

const TEST_SCHEDULE_ID: &str = "test_schedule_id";
const TEST_SCHEDULE_VERSION: u64 = 1;

pub async fn persist_snapshot(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req =
        factory.create_insert_dispatcher_snapshot_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);

    save_schedule(store, schedule.clone()).await?;

    // when
    store.apply_dispatch_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await?;
    match result {
        DispatchSessionInitData::Restorable(t) if t.actual.actuals.is_empty() => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotのみ保存の場合は、actualが空の復元可能なスケジュールが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub async fn persist_full(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req = factory.create_full_persistence_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);

    save_schedule(store, schedule.clone()).await?;

    // when
    store.apply_dispatch_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await?;
    match result {
   DispatchSessionInitData::Restorable(_)=> Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotとactual両方保存の場合は、復元可能なスケジュールが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub async fn persist_elem_actual(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req = factory
        .create_upsert_timeline_element_actual_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);

    save_schedule(store, schedule.clone()).await?;

    // when
    store.apply_dispatch_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await;
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::BrokenDataDetected { .. }) => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotなしでactualのみ保存の場合は、IoError::BrokenDataDetectedエラーが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub async fn persist_task_actual(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req = factory
        .create_upsert_task_completion_actual_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);

    save_schedule(store, schedule.clone()).await?;
    // when
    store.apply_dispatch_persistence_request(req.into()).await?;

    // then
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await;
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::BrokenDataDetected { .. }) => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotなしでactualのみ保存の場合は、IoError::BrokenDataDetectedエラーが返るはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}
