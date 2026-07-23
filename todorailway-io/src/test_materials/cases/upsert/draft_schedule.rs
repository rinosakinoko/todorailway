use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory, cases::upsert::helper::custom_assert},
};

pub async fn upsert_new_draft_schedule(
    store: &'static impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new().create_draft_schedule("test_1", 1);

    // when
    let upsert_type = UpsertOpType::DraftSchedule(schedule.clone());
    store.upsert(upsert_type).await?;

    // then
    let loaded = store.load_draft_schedule("test_1", 1).await?;
    custom_assert(schedule, loaded)
}

pub async fn upsert_existing_draft_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let version = 1;
    let schedule_old = {
        let mut s = TestDataFactory::new().create_draft_schedule(id, version);
        s.name = "old schedule".to_string().into();
        s
    };
    store
        .upsert(UpsertOpType::DraftSchedule(schedule_old.clone()))
        .await?;

    let schedule_new = {
        let mut s = schedule_old.clone();
        s.name = "updated schedule".to_string().into();
        s
    };

    // when
    store
        .upsert(UpsertOpType::DraftSchedule(schedule_new.clone()))
        .await?;

    // then
    let loaded_schedule = store.load_draft_schedule(id, version).await?;
    custom_assert(schedule_new, loaded_schedule)
}
