use crate::{
    SaveOpType, TodorailwayStore,
    error::IoErrorKind,
    test_materials::{IoTestError, TestDataFactory},
};
pub async fn save_schedule_happy_path(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_1_v2 = TestDataFactory::new().create_schedule("test_1", 2);
    let schedule_2_v1 = TestDataFactory::new().create_schedule("test_2", 1);

    // when
    store
        .save(SaveOpType::Schedule(schedule_1_v1.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_1_v2.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_2_v1.clone()))
        .await?;

    // then
    Ok(())
}

pub async fn already_archived_schedule_is_not_saved_again(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = {
        let mut s = TestDataFactory::new().create_schedule("test_1", 1);
        s.is_archived = true;
        s
    };
    let schedule_1_v2 = TestDataFactory::new().create_schedule("test_1", 2);

    store
        .save(SaveOpType::Schedule(schedule_1_v1.clone()))
        .await?;

    // when
    let result = store
        .save(SaveOpType::Schedule(schedule_1_v2.clone()))
        .await;

    // then
    const FAILED_ASSERTION_MESSAGE: &str = "すでにarchiveされているスケジュールの新バージョンを保存しようとした場合、AlreadyArchivedが返るはずだが、異なる結果が返されました";
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::AlreadyArchived { .. }) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: FAILED_ASSERTION_MESSAGE.to_string(),
            source: Some(Box::new(e)),
        }),
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: FAILED_ASSERTION_MESSAGE.to_string(),
            source: None,
        }),
    }
}

pub async fn old_version_schedule_get_archived_after_new_one_saved(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_v2 = TestDataFactory::new().create_schedule("test_1", 2);

    // when
    store
        .save(SaveOpType::Schedule(schedule_v1.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_v2.clone()))
        .await?;

    // then
    let saved_v1 = store.load_schedule_force("test_1", Some(1)).await?;
    if saved_v1.is_archived {
        Ok(())
    } else {
        Err(IoTestError::AssertionFailed {
            details: "古いversionのscheduleはarchiveされるべきだが、archiveされていません"
                .to_string(),
            source: None,
        })
    }
}
pub async fn save_schedule_with_old_version_fails(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_v2 = TestDataFactory::new().create_schedule("test_1", 2);

    store
        .save(SaveOpType::Schedule(schedule_v2.clone()))
        .await?;

    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);

    // when
    let result = store.save(SaveOpType::Schedule(schedule_v1.clone())).await;

    // then
    const FAILED_ASSERTION_MESSAGE: &str = "古いversionのscheduleを保存しようとした場合、VersionInconsistencyが返るはずだが、異なる結果が返されました";
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::VersionInconsistency { .. }) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: FAILED_ASSERTION_MESSAGE.to_string(),
            source: Some(Box::new(e)),
        }),
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: FAILED_ASSERTION_MESSAGE.to_string(),
            source: None,
        }),
    }
}

pub async fn save_schedule_with_same_version_fails(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);

    store
        .save(SaveOpType::Schedule(schedule_v1.clone()))
        .await?;

    // when
    let result = store.save(SaveOpType::Schedule(schedule_v1.clone())).await;

    // then
    const FAILED_ASSERTION_MESSAGE: &str = "同じversionのscheduleを保存しようとした場合、VersionInconsistencyが返るはずだが、異なる結果が返されました";
    match result {
        Err(e) if matches!(e.kind, IoErrorKind::VersionInconsistency { .. }) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: FAILED_ASSERTION_MESSAGE.to_string(),
            source: Some(Box::new(e)),
        }),
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: FAILED_ASSERTION_MESSAGE.to_string(),
            source: None,
        }),
    }
}
