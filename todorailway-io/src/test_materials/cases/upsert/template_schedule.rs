use chrono::NaiveTime;

use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory, cases::upsert::helper::custom_assert,
        temp_sche_into_for_persist,
    },
};
fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn upsert_new_template_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule =
        TestDataFactory::new().create_template_schedule_for_persistence("test_1", base_time());

    // when
    let upsert_type = UpsertOpType::TemplateSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // then
    let loaded = {
        let l = store.load_template_schedule("test_1").await?;
        temp_sche_into_for_persist(l)
    };
    custom_assert(schedule, loaded)
}

pub async fn upsert_existing_template_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let schedule_old = {
        let mut s =
            TestDataFactory::new().create_template_schedule_for_persistence(id, base_time());
        s.name = "old schedule".to_string();
        s
    };
    store
        .upsert(UpsertOpType::TemplateSchedule(schedule_old.clone()))
        .await?;

    let schedule_new = {
        let mut s = schedule_old.clone();
        s.name = "updated schedule".to_string();
        s
    };

    // when
    store
        .upsert(UpsertOpType::TemplateSchedule(schedule_new.clone()))
        .await?;

    // then
    let loaded_schedule = {
        let l = store.load_template_schedule(id).await?;
        temp_sche_into_for_persist(l)
    };
    custom_assert(schedule_new, loaded_schedule)
}
