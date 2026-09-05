use crate::{
    SaveOpType, TodorailwayStore,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn load_schedule_list_works(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_2_v1 = TestDataFactory::new().create_schedule("test_2", 1);
    let save_type_1 = SaveOpType::Schedule(schedule_1_v1.clone());
    let save_type_2 = SaveOpType::Schedule(schedule_2_v1.clone());
    store.save(save_type_1).await?;
    store.save(save_type_2).await?;

    // when
    let loaded = store.load_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    let found_1 = summaries.iter().any(|s| s.schedule_id == "test_1");
    let found_2 = summaries.iter().any(|s| s.schedule_id == "test_2");

    if !found_1 || !found_2 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to find both 'test_1' and 'test_2' schedules in the list, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}

pub async fn return_not_archived_schedules_only_in_list(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_2_v1 = {
        let mut s = TestDataFactory::new().create_schedule("test_2", 1);
        s.is_archived = true;
        s
    };
    let save_type_1 = SaveOpType::Schedule(schedule_1_v1.clone());
    let save_type_2 = SaveOpType::Schedule(schedule_2_v1.clone());
    store.save(save_type_1).await?;
    store.save(save_type_2).await?;

    // when
    let loaded = store.load_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    let found_1 = summaries.iter().any(|s| s.schedule_id == "test_1");
    let found_2 = summaries.iter().any(|s| s.schedule_id == "test_2");

    if !found_1 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to find 'test_1' schedules in the list, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }
    if found_2 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected NOT to find 'test_2' schedules in the list (because it's archived), but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}

pub async fn return_latest_version_schedules_only_in_list(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_1_v2 = TestDataFactory::new().create_schedule("test_1", 2);
    let save_type_1 = SaveOpType::Schedule(schedule_1_v1.clone());
    let save_type_2 = SaveOpType::Schedule(schedule_1_v2.clone());
    store.save(save_type_1).await?;
    store.save(save_type_2).await?;

    // when
    let loaded = store.load_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    let found_v1 = summaries
        .iter()
        .any(|s| s.schedule_id == "test_1" && s.version == 1);
    let found_v2 = summaries
        .iter()
        .any(|s| s.schedule_id == "test_1" && s.version == 2);

    if found_v1 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected NOT to find version 1 of 'test_1' schedules in the list, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }
    if !found_v2 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to find version 2 of 'test_1' schedules in the list, but didn't find, instead found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}

pub async fn return_empty_list_when_no_schedules(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // when
    let loaded = store.load_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    if !summaries.is_empty() {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected an empty list of schedules, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
