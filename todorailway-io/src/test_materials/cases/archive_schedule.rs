use crate::{
    TodorailwayStore,
    test_materials::{IoTestError, TestDataFactory, save_schedule},
};

const TEST_SCHEDULE_ID: &str = "test_schedule_id";
const TEST_SCHEDULE_VERSION: u64 = 1;

pub async fn archived_schedule_has_indempotent_behavior(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule.clone()).await?;

    // when
    store
        .archive_schedule(TEST_SCHEDULE_ID, Some(TEST_SCHEDULE_VERSION))
        .await?;
    let result = store
        .archive_schedule(TEST_SCHEDULE_ID, Some(TEST_SCHEDULE_VERSION))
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

pub async fn without_version_archives_all_versions(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule_v1 = factory.create_schedule(TEST_SCHEDULE_ID, 1);
    let schedule_v2 = factory.create_schedule(TEST_SCHEDULE_ID, 2);
    save_schedule(store, schedule_v1.clone()).await?;
    save_schedule(store, schedule_v2.clone()).await?;

    // when
    store.archive_schedule(TEST_SCHEDULE_ID, None).await?;

    // then
    let load_result_v1 = store.load_schedule_force(TEST_SCHEDULE_ID, Some(1)).await?;
    let load_result_v2 = store.load_schedule_force(TEST_SCHEDULE_ID, Some(2)).await?;

    match (load_result_v1.is_archived, load_result_v2.is_archived) {
        (true, true) => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "archive処理後にScheduleの読み込みに成功しました。archive処理が行われていない可能性があります。".to_string(),
            source: None,
        }),
    }
}
