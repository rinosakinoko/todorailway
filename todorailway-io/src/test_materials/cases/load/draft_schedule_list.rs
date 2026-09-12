use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn load_draft_schedule_list_works(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1 = TestDataFactory::new().create_draft_schedule("test_1", 1);
    let schedule_2 = TestDataFactory::new().create_draft_schedule("test_2", 1);
    let upsert_type_1 = UpsertOpType::DraftSchedule(schedule_1.clone());
    let upsert_type_2 = UpsertOpType::DraftSchedule(schedule_2.clone());
    store.upsert(upsert_type_1).await?;
    store.upsert(upsert_type_2).await?;

    // when
    let loaded = store.load_draft_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.draft_schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    let found_1 = summaries.iter().any(|s| s.draft_schedule_id == "test_1");
    let found_2 = summaries.iter().any(|s| s.draft_schedule_id == "test_2");

    if !found_1 || !found_2 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to find both 'test_1' and 'test_2' draft schedules in the list, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
pub async fn return_empty_list_when_no_draft_schedules(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // when
    let loaded = store.load_draft_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.draft_schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    if !summaries.is_empty() {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected an empty list of draft schedules, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
