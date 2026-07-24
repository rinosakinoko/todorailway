use chrono::NaiveTime;

use crate::{
    SaveOpType, TodorailwayStore,
    error::IoErrorKind,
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

pub async fn load_latest_schedule(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule_v1.clone());
    store.save(save_type).await?;

    let schedule_v2 = {
        let mut s = schedule_v1.clone();
        s.version = 2;
        s
    };
    let save_type = SaveOpType::Schedule(schedule_v2.clone());
    store.save(save_type).await?;

    let schedule_v3 = {
        let mut s = schedule_v2.clone();
        s.version = 3;
        s
    };
    let save_type = SaveOpType::Schedule(schedule_v3.clone());
    store.save(save_type).await?;

    // when
    let loaded = store.load_schedule("test_1").await;

    // then
    load_assert(schedule_v3, loaded)
}

pub async fn does_not_load_archived_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_v1 = TestDataFactory::new().create_schedule("test_1", 1);
    let save_type = SaveOpType::Schedule(schedule_v1.clone());
    store.save(save_type).await?;

    let schedule_v2 = {
        let mut s = schedule_v1.clone();
        s.version = 2;
        s
    };
    let save_type = SaveOpType::Schedule(schedule_v2.clone());
    store.save(save_type).await?;
    store.archive_schedule("test_1", None).await?;

    // when
    let loaded = store.load_schedule("test_1").await;

    // then
    match loaded {
        Ok(_) => Err(IoTestError::AssertionFailed {
            details: "archiveされたscheduleはloadできないはずだが、loadできてしまった".to_string(),
            source: None,
        }),
        Err(e) if matches!(e.kind, IoErrorKind::AlreadyArchived { .. }) => Ok(()),
        Err(e) => Err(IoTestError::AssertionFailed {
            details: "archiveされたscheduleをloadしようとした際に、想定外のエラーが発生しました"
                .to_string(),
            source: Some(Box::new(e)),
        }),
    }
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
