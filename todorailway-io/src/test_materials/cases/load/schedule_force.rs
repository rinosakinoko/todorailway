use crate::{
    SaveOpType, TodorailwayStore,
    error::IoErrorKind,
    test_materials::{IoTestError, TestDataFactory, cases::load::helper::load_assert},
};
pub async fn load_schedule_force_success(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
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
    let loaded_1_v1 = store.load_schedule_force("test_1", 1).await;
    let loaded_1_v2 = store.load_schedule_force("test_1", 2).await;
    let loaded_2_v1 = store.load_schedule_force("test_2", 1).await;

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
