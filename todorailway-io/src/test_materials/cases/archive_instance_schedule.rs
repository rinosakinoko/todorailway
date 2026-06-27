use crate::{
    DispatchSessionInitData, TodorailwayStore,
    test_materials::{IoTestError, TestDataFactory},
};

const TEST_SCHEDULE_ID: &str = "test_schedule_id";
const TEST_SCHEDULE_VERSION: u64 = 1;

pub async fn archived_schedule_is_not_loaded_as_next_available_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    store.save_instance_schedule(schedule.clone()).await?;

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
        .archive_instance_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION)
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

pub async fn archived_schedule_has_indempotent_behavior(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    store.save_instance_schedule(schedule.clone()).await?;

    // when
    store
        .archive_instance_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION)
        .await?;
    let result = store
        .archive_instance_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION)
        .await;

    // then
    match result {
        Ok(()) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: format!(
                "同じスケジュールを複数回アーカイブしてもエラーにならないはずですが、エラーが発生しました: {}",
                e
            ),
            source: Some(Box::new(e)),
        }),
    }
}
