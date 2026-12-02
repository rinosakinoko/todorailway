// ! これだけバージョンとかもしっかり確認すること！！
use crate::{
    DeleteOpType, SaveOpType, TodorailwayStore,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::delete::helper::{delete_assert, not_found_assert},
    },
};

pub async fn delete_schedule_success(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let version = 1;
    let schedule = TestDataFactory::new().create_schedule(id, version);

    store.save(SaveOpType::Schedule(schedule.clone())).await?;

    // when
    let delete_result = store
        .delete(DeleteOpType::Schedule {
            schedule_id: id.to_string(),
        })
        .await;

    // then
    let load_result = store.load_schedule_force(id, Some(version)).await;
    delete_assert(schedule, delete_result, load_result)
}

pub async fn delete_schedule_at_every_version(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let version = 1;
    let schedule_v1 = TestDataFactory::new().create_schedule(id, version);
    let schedule_v2 = {
        let mut s = schedule_v1.clone();
        s.version = 2;
        s
    };

    store
        .save(SaveOpType::Schedule(schedule_v1.clone()))
        .await?;
    store
        .save(SaveOpType::Schedule(schedule_v2.clone()))
        .await?;

    // when
    let delete_result = store
        .delete(DeleteOpType::Schedule {
            schedule_id: id.to_string(),
        })
        .await;

    // then
    let load_result = store.load_schedule(id).await;
    delete_assert(schedule_v2, delete_result, load_result)?;

    let load_result_v1 = store.load_schedule_force(id, Some(1)).await;
    let load_result_v2 = store.load_schedule_force(id, Some(2)).await;

    match (load_result_v1, load_result_v2) {
        (Err(_), Err(_)) => Ok(()),
        (Ok(_), Ok(_)) => Err(IoTestError::AssertionFailed {
            details: "削除処理後にScheduleの読み込みに成功しました。削除処理が行われていない可能性があります。".to_string(),
            source: None,
        }),
        (Err(_), Ok(_)) => Err(IoTestError::AssertionFailed {
            details: "削除処理後に最新バージョンの読み込みに成功しました。Scheduleの削除処理は、指定されたIDをもつScheduleのすべてのバージョンを削除するように実装してください。".to_string(),
            source: None,
        }),
        (Ok(_), Err(_)) => Err(IoTestError::AssertionFailed {
            details: "削除処理後に、旧バージョンの読み込みに成功しました。Scheduleの削除処理は、指定されたIDをもつScheduleのすべてのバージョンを削除するように実装してください。".to_string(),
            source: None,
        }),
    }
}

pub async fn error_when_delete_not_existing_schedule(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let version = 1;
    let schedule = TestDataFactory::new().create_schedule(id, version);

    store.save(SaveOpType::Schedule(schedule.clone())).await?;

    // when
    let res = store
        .delete(DeleteOpType::Schedule {
            schedule_id: "not_existing_id".to_string(),
        })
        .await;

    // then

    not_found_assert(res)
}
