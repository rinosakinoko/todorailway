use chrono::NaiveTime;

use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory, cases::upsert::helper::custom_assert},
};

fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn upsert_new_draft_template_schedule(
    store: &'static impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new().create_draft_template_schedule("test_1", base_time());

    // when
    let upsert_type = UpsertOpType::DraftTemplateSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // then
    let loaded = store.load_draft_template_schedule("test_1").await?;
    custom_assert(schedule, loaded)
}

pub async fn upsert_existing_draft_template_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let schedule_old = {
        let mut s = TestDataFactory::new().create_draft_template_schedule(id, base_time());
        s.name = "old schedule".to_string().into();
        s
    };
    store
        .upsert(UpsertOpType::DraftTemplateSchedule(schedule_old.clone()))
        .await?;

    let schedule_new = {
        let mut s = schedule_old.clone();
        s.name = "updated schedule".to_string().into();
        s
    };

    // when
    store
        .upsert(UpsertOpType::DraftTemplateSchedule(schedule_new.clone()))
        .await?;

    // then
    let loaded_schedule = store.load_draft_template_schedule(id).await?;
    custom_assert(schedule_new, loaded_schedule)
}
