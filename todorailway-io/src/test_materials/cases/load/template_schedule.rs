use chrono::NaiveTime;

use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::load::helper::{load_assert, not_found_assert},
        temp_sche_into_for_persist,
    },
};
fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn load_template_schedule_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule =
        TestDataFactory::new().create_template_schedule_for_persistence("test_1", base_time());
    let upsert_type = UpsertOpType::TemplateSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded = store.load_template_schedule("test_1").await;

    // then
    let loaded = loaded.map(temp_sche_into_for_persist);
    load_assert(schedule, loaded)
}

pub async fn error_when_load_not_existing_template_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule =
        TestDataFactory::new().create_template_schedule_for_persistence("test_1", base_time());
    let upsert_type = UpsertOpType::TemplateSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded_schedule = store.load_template_schedule("not_existing_id").await;

    // then

    not_found_assert(loaded_schedule)
}
