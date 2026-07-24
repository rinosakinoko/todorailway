use crate::{
    SaveOpType, TodorailwayStore,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::load::helper::{load_assert, not_found_assert},
    },
};
pub async fn load_schedule_force_with_version_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_1_v2 = TestDataFactory::new().create_schedule("test_1", 2);
    let schedule_2_v1 = TestDataFactory::new().create_schedule("test_2", 1);

    store
        .save(SaveOpType::Schedule(schedule_1_v1.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_1_v2.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_2_v1.clone()))
        .await?;

    // when
    let loaded_1_v1 = store.load_schedule_force("test_1", Some(1)).await;
    let loaded_1_v2 = store.load_schedule_force("test_1", Some(2)).await;
    let loaded_2_v1 = store.load_schedule_force("test_2", Some(1)).await;

    // then

    // loaded_1_v1はarchiveされているので、is_archivedをfalseにして比較する
    let loaded_1_v1 = {
        loaded_1_v1.map(|mut s| {
            s.is_archived = false;
            s
        })
    };
    load_assert(schedule_1_v1, loaded_1_v1)?;
    load_assert(schedule_1_v2, loaded_1_v2)?;
    load_assert(schedule_2_v1, loaded_2_v1)
}

pub async fn load_schedule_force_without_version_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let schedule_1_v2 = TestDataFactory::new().create_schedule("test_1", 2);
    let schedule_2_v1 = TestDataFactory::new().create_schedule("test_2", 1);

    store
        .save(SaveOpType::Schedule(schedule_1_v1.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_1_v2.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_2_v1.clone()))
        .await?;

    // when
    let loaded_1_v2 = store.load_schedule_force("test_1", None).await;

    // then
    load_assert(schedule_1_v2, loaded_1_v2)
}

pub async fn error_when_load_schedule_with_not_existing_id(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule.clone());
    store.save(save_type).await?;

    // when
    let loaded_wrong_id = store.load_schedule_force("not_existing_id", Some(1)).await;

    // then
    not_found_assert(loaded_wrong_id)
}

pub async fn error_when_load_schedule_with_not_existing_version(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule.clone());
    store.save(save_type).await?;

    // when
    let loaded_wrong_version = store.load_schedule_force("test_1", Some(2)).await;

    // then
    not_found_assert(loaded_wrong_version)
}
