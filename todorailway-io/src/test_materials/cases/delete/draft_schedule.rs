use crate::{
    DeleteOpType, TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::delete::helper::{delete_assert, not_found_assert},
    },
};

pub async fn delete_draft_schedule_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let schedule = TestDataFactory::new().create_draft_schedule(id, 1);

    store
        .upsert(UpsertOpType::DraftSchedule(schedule.clone()))
        .await?;

    // when
    let delete_result = store
        .delete(DeleteOpType::DraftSchedule {
            draft_schedule_id: id.to_string(),
        })
        .await;

    // then
    let load_result = store.load_draft_schedule(id).await;
    delete_assert(schedule, delete_result, load_result)
}

pub async fn error_when_delete_not_existing_draft_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let schedule = TestDataFactory::new().create_draft_schedule(id, 1);

    store
        .upsert(UpsertOpType::DraftSchedule(schedule.clone()))
        .await?;

    // when
    let res = store
        .delete(DeleteOpType::DraftSchedule {
            draft_schedule_id: "not_existing_id".to_string(),
        })
        .await;

    // then

    not_found_assert(res)
}
