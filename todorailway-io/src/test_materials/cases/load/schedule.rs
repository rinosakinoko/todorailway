use chrono::NaiveTime;

use crate::{
    SaveOpType, TodorailwayStore,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::load::helper::{load_assert, not_found_assert},
    },
};
fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn load_schedule_success(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule.clone());
    store.save(save_type).await?;

    // when
    let loaded = store.load_schedule("test_1").await;

    // then
    load_assert(schedule, loaded)
}

pub async fn error_when_load_not_existing_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule.clone());
    store.save(save_type).await?;

    // when
    let loaded = store.load_schedule("not_existing_id").await;

    // then
    not_found_assert(loaded)
}

pub async fn old_version_schedule_get_archived_after_new_one_saved(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_v2 = TestDataFactory::new().create_schedule("test_1", 2);

    // when
    store
        .save(SaveOpType::Schedule(schedule_v1.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_v2.clone()))
        .await?;

    // then
    let saved_v1 = store.load_schedule_force("test_1", 1).await?;
    if saved_v1.is_archived {
        Ok(())
    } else {
        Err(IoTestError::AssertionFailed {
            details: "古いversionのscheduleはarchiveされるべきだが、archiveされていません"
                .to_string(),
            source: None,
        })
    }
}
