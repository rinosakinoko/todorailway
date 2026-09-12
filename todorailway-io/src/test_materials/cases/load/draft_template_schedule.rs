use chrono::NaiveTime;

use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::load::helper::{load_assert, not_found_assert},
        draft_temp_sche_into_for_persist,
    },
};
fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn load_draft_template_schedule_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new()
        .create_draft_template_schedule_for_persistence("test_1", base_time());
    let upsert_type = UpsertOpType::DraftTemplateSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded = store.load_draft_template_schedule("test_1").await;

    // then
    let loaded = loaded.map(draft_temp_sche_into_for_persist);
    load_assert(schedule, loaded)
}

pub async fn error_when_load_not_existing_draft_template_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new()
        .create_draft_template_schedule_for_persistence("test_1", base_time());
    let upsert_type = UpsertOpType::DraftTemplateSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded_schedule = store.load_draft_template_schedule("not_existing_id").await;

    // then

    not_found_assert(loaded_schedule)
}
