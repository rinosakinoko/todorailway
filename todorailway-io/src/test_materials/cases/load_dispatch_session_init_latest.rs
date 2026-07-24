use crate::{
    DispatchSessionInitData, TodorailwayStore, error::IoErrorKind, test_materials::{IoScheduleEditor, IoTestError, TestDataFactory, save_schedule}
};

const TEST_SCHEDULE_ID: &str = "test_schedule_id";
const TEST_SCHEDULE_VERSION: u64 = 1;

pub async fn next_available_schedule_means_the_schedule_that_is_not_archived_and_has_the_earliest_start_time(
    store: &impl TodorailwayStore
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule_1 = factory
        .create_schedule("schedule_1", 1)
        .is_archived(true)
        .start_time(TestDataFactory::base_time());
    let schedule_2 = factory
        .create_schedule("schedule_2", 1)
        .start_time(TestDataFactory::base_time_plus_hours(1));
    let schedule_3 = factory
        .create_schedule("schedule_3", 1)
        .start_time(TestDataFactory::base_time_plus_hours(2));

        save_schedule(store, schedule_1).await?;
        save_schedule(store, schedule_2).await?;
        save_schedule(store, schedule_3).await?;

    // when
    let result = store.load_next_available_dispatch_session_init().await?;

    // then
    match result {
        DispatchSessionInitData::ScheduleWithoutRestoration(s) if s.id == "schedule_2" => Ok(()),
        DispatchSessionInitData::ScheduleWithoutRestoration(_)=> Err(IoTestError::AssertionFailed {
            details:
                "「未archiveのうち、最も開始時刻が早いscheduleを返す」という実装規約に反しています"
                    .to_string(),
            source: None,
        }),
        DispatchSessionInitData::NoSchedule => Err(IoTestError::AssertionFailed {
            details:
                "load可能なinstance scheduleが保存されているにもかかわらず、NoScheduleが返されました"
                    .to_string(),
            source: None,
        }),
        DispatchSessionInitData::Restorable(_)=> Err(IoTestError::AssertionFailed {
            details:
                "テストケースの条件では、復元可能なスケジュールは存在しないはずだが、復元可能なスケジュールが返されました"
                    .to_string(),
            source: None,
        }),
    
    }
}


pub async fn archived_schedule_is_not_loaded_as_next_available_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule.clone()).await?;

    // assert precondition
    let pre_result = store.load_next_available_dispatch_session_init().await?;
    // この時点ではまだスケジュールはアーカイブされていないため、利用可能なスケジュールとして存在するはず
    match pre_result {
        DispatchSessionInitData::ScheduleWithoutRestoration(s) if s.id == TEST_SCHEDULE_ID => (),
        _ => return Err(IoTestError::AssertionFailed {
            details: "テストの前提条件が満たされていません。未archiveのスケジュールであるにもかかわらず、`load_next_available_dispatch_session_init`で取得できませんでした。スケジュールが正しく保存されていることを確認してください".to_string(),
            source: None,
         }),
    }

    // when
    store
        .archive_schedule(TEST_SCHEDULE_ID, Some(TEST_SCHEDULE_VERSION))
        .await?;

    // then
    let result = store.load_next_available_dispatch_session_init().await?;

    match result {
        DispatchSessionInitData::NoSchedule => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "スケジュールがアーカイブされている場合は、利用可能なスケジュールがないと判断されるはずだが、異なる結果が返されました".to_string(),
            source: None
        }),
    }
}


pub async fn restorable_when_both_actual_and_snapshot_exist( store: &impl TodorailwayStore) ->Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req = factory.create_full_persistence_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule.clone()).await?;
    store.apply_dispatch_persistence_request(req.into()).await?;

    // when
    let result = store.load_next_available_dispatch_session_init().await?;

    // then
    match result {
        DispatchSessionInitData::Restorable(_)=> Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotとactual両方存在する場合は、復元可能なスケジュールが返るはずだが、異なる結果が返されました".to_string(),
            source: None,
        }),
    }
}

pub async fn schedule_without_restoration_when_neither_actual_nor_snapshot_exist(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule).await?;

    // when
    let result = store.load_next_available_dispatch_session_init().await?;

    // then
    match result {
        DispatchSessionInitData::ScheduleWithoutRestoration(_)=> Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotもactualも存在しない場合は、初期化情報なしのスケジュールが返るはずだが、異なる結果が返されました".to_string(),
            source: None,
        }),
    }
}

pub async fn schedule_without_restoration_when_only_snapshot_exists(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req =
        factory.create_insert_dispatcher_snapshot_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule).await?;
    store.apply_dispatch_persistence_request(req.into()).await?;

    // when
    let result = store.load_next_available_dispatch_session_init().await?;

    // then
    match result {
        DispatchSessionInitData::Restorable(t) if t.actual.actuals.is_empty() => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotのみ存在する場合は、actualが空の復元可能なスケジュールが返るはずだが、異なる結果が返されました".to_string(),
            source: None,
        }),
    }
}

pub async fn broken_data_detected_when_only_actual_exists(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let req =
        factory.create_upsert_timeline_element_actual_request(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule).await?;
    store.apply_dispatch_persistence_request(req.into()).await?;

    // when
    let result = store.load_next_available_dispatch_session_init().await;

    // then
    match result {
       Err(e) if matches!(e.kind, IoErrorKind::BrokenDataDetected { .. })=> Ok(()),
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: "actualのみ存在する場合は、データの不整合が検知されるはずだが、実際にはロードに成功してしまいました".to_string(),
            source: None,
        }),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: format!("actualのみ存在する場合は、データの不整合が検知されるはずだが、別の予期せぬエラーが発生しました: {}", e),
            source: None,
        }),
    }
}