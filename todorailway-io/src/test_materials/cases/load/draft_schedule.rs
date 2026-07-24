use chrono::NaiveTime;

use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::load::helper::{load_assert, not_found_assert},
    },
};
fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn load_draft_schedule_success(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let draft_schedule = TestDataFactory::new().create_draft_schedule("test_1", 1);
    let upsert_type = UpsertOpType::DraftSchedule(draft_schedule.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded = store.load_draft_schedule("test_1").await;

    // then
    load_assert(draft_schedule, loaded)
}

pub async fn error_when_load_not_existing_draft_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_schedule = TestDataFactory::new().create_draft_schedule("test_1", 1);
    let upsert_type = UpsertOpType::DraftSchedule(draft_schedule.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded = store.load_draft_schedule("not_existing_id").await;

    // then
    not_found_assert(loaded)
}
