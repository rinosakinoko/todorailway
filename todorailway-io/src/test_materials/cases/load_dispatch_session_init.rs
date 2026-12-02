use crate::{
    ScheduleAndExecutionData, SaveOpType, TodorailwayStore,
    error::IoErrorKind,
    test_materials::{IoTestError, TestDataFactory, save_schedule},
};

const TEST_SCHEDULE_ID: &str = "test_schedule_id";
const TEST_SCHEDULE_VERSION: u64 = 1;

pub async fn archived_schedule_is_not_loadable(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule.clone()).await?;

    // assert precondition
    let pre_result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await?;

    // この時点ではまだスケジュールはアーカイブされていないため、利用可能なスケジュールとして存在するはず
    match pre_result {
        ScheduleAndExecutionData{  schedule:s,.. } if s.id == TEST_SCHEDULE_ID => (),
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
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await;
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::AlreadyArchived { .. }) => Ok(()),
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: "archive済みのスケジュールは、取得できないはずだが、取得できてしまいました"
                .to_string(),
            source: None,
        }),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: format!(
                "archive済みのスケジュールは、取得できないはずだが、別の予期せぬエラーが発生しました: {}",
                e
            ),
            source: None,
        }),
    }
}

pub async fn load_latest_version_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule_v1.clone());
    store.save(save_type).await?;

    let schedule_v2 = {
        let mut s = schedule_v1.clone();
        s.version = 2;
        s
    };
    let save_type = SaveOpType::Schedule(schedule_v2.clone());
    store.save(save_type).await?;

    let schedule_v3 = {
        let mut s = schedule_v2.clone();
        s.version = 3;
        s
    };
    let save_type = SaveOpType::Schedule(schedule_v3.clone());
    store.save(save_type).await?;
    // when
    let loaded = store.load_dispatch_session_init("test_1").await?;
    // then
    match loaded {
        ScheduleAndExecutionData { ref execution, .. } if let Some(e) = execution => {
            Err(IoTestError::AssertionFailed {
                details: format!(
                    "Expected to load latest version of schedule without execution, but got execution with version {}.",
                    e.0.schedule_version
                ),
                source: None,
            })
        }
        ScheduleAndExecutionData { schedule: s, .. } if s.version == 3 => Ok(()),
        ScheduleAndExecutionData { schedule: s, .. } => Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to load latest version of schedule, but got version {}.",
                s.version
            ),
            source: None,
        }),
    }
}

pub async fn return_not_fount_when_schedule_is_not_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    save_schedule(store, schedule.clone()).await?;

    // when
    let result = store
        .load_dispatch_session_init("non_existing_schedule_id")
        .await;

    // then
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::NotFound { .. }) => Ok(()),
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: "存在しないスケジュールは、取得できないはずだが、取得できてしまいました"
                .to_string(),
            source: None,
        }),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: format!(
                "存在しないスケジュールは、取得できないはずだが、別の予期せぬエラーが発生しました: {}",
                e
            ),
            source: None,
        }),
    }
}
