use crate::{
    DeleteOpType, TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::delete::helper::{delete_assert, not_found_assert},
        draft_temp_sche_into_for_persist,
    },
};
fn base_time() -> chrono::NaiveTime {
    chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap()
}

pub async fn delete_draft_template_schedule_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let schedule =
        TestDataFactory::new().create_draft_template_schedule_for_persistence(id, base_time());

    store
        .upsert(UpsertOpType::DraftTemplateSchedule(schedule.clone()))
        .await?;

    // when
    let delete_result = store
        .delete(DeleteOpType::DraftTemplateSchedule {
            draft_template_schedule_id: id.to_string(),
        })
        .await;

    // then
    let load_result = store
        .load_draft_template_schedule(id)
        .await
        .map(draft_temp_sche_into_for_persist);

    delete_assert(schedule, delete_result, load_result)
}

pub async fn error_when_delete_not_existing_draft_template_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let schedule =
        TestDataFactory::new().create_draft_template_schedule_for_persistence(id, base_time());

    store
        .upsert(UpsertOpType::DraftTemplateSchedule(schedule.clone()))
        .await?;

    // when
    let res = store
        .delete(DeleteOpType::DraftTemplateSchedule {
            draft_template_schedule_id: "not_existing_id".to_string(),
        })
        .await;

    // then

    not_found_assert(res)
}
