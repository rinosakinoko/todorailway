use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn true_when_draft_schedule_with_specified_id_is_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_schedule_id";
    let version = 1;
    let schedule = TestDataFactory::new().create_draft_schedule(draft_id, version);
    let id_source = schedule.id_source.clone();
    store.upsert(UpsertOpType::DraftSchedule(schedule)).await?;

    // when
    let is_editing = store.schedule_is_editing(&id_source).await?;

    // then
    if !is_editing {
        Err(IoTestError::AssertionFailed {
            details: "Expected schedule_is_editing to return true for existing draft schedule, but got false.".to_string(),
            source: None,
        })
    } else {
        Ok(())
    }
}

pub async fn false_when_draft_schedule_with_specified_id_is_not_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_schedule_id";
    let version = 1;
    let schedule = TestDataFactory::new().create_draft_schedule(draft_id, version);
    store.upsert(UpsertOpType::DraftSchedule(schedule)).await?;

    // when
    let is_editing = store
        .schedule_is_editing("non_existing_schedule_id")
        .await?;

    // then
    if is_editing {
        Err(IoTestError::AssertionFailed {
            details: "Expected schedule_is_editing to return false for non-existing draft schedule, but got true.".to_string(),
            source: None,
        })
    } else {
        Ok(())
    }
}
