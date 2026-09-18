use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn return_draft_id_when_draft_schedule_with_specified_id_is_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_schedule_id";
    let version = 1;
    let schedule = TestDataFactory::new().create_draft_schedule(draft_id, version);
    let id_source = schedule.id_source.clone();
    store.upsert(UpsertOpType::DraftSchedule(schedule)).await?;

    // when
    let draft_id = store.find_draft_id_by_schedule_id(&id_source).await?;

    // then
    if let Some(draft_id) = draft_id {
        if draft_id != "test_schedule_id" {
            return Err(IoTestError::AssertionFailed {
                details: format!(
                    "Expected to return specific draft id for schedule id, but got {}.",
                    draft_id
                ),
                source: None,
            });
        }
        Ok(())
    } else {
        Err(IoTestError::AssertionFailed {
            details: "Expected  to return specific draft id for schedule id, but got None."
                .to_string(),
            source: None,
        })
    }
}

pub async fn return_none_when_draft_schedule_with_specified_id_is_not_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_schedule_id";
    let version = 1;
    let schedule = TestDataFactory::new().create_draft_schedule(draft_id, version);
    store.upsert(UpsertOpType::DraftSchedule(schedule)).await?;

    // when
    let draft_id = store
        .find_draft_id_by_schedule_id("non_existing_schedule_id")
        .await?;

    // then
    if let Some(draft_id) = draft_id {
        Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to return None for non-existing schedule id, but got {}.",
                draft_id
            ),
            source: None,
        })
    } else {
        Ok(())
    }
}
