mod common;
use chrono::TimeDelta;
use todorailway_contracts::{DispatchCommand, OperationCommand, SessionInfo};
use todorailway_engine::TodorailwayEngine;
use uuid::Uuid;

use crate::common::{base_time, gen_schedule_fixture_2path_1elem_tasks};

#[tokio::test]
async fn dispatchable_with_uuid() {
    // given
    let mut engine = {
        let store = common::MockStoreInMemory::new();
        TodorailwayEngine::new(Box::new(store))
    };
    let schedule_id = gen_schedule_fixture_2path_1elem_tasks(&mut engine).await;

    type OC = OperationCommand;
    type DC = DispatchCommand;

    // flow
    engine
        .apply_operation_command(OC::InitDispatchSession {
            schedule_id: *schedule_id.as_uuid(),
        })
        .await
        .unwrap();

    // 待機 -> セグメント -> バッファ -> 待機 -> セグメント -> バッファ -> 終了画面
    for i in 0..6 {
        engine
            .apply_dispatch_command(DC::Progress {
                now: base_time(TimeDelta::minutes(10 * i)),
            })
            .await
            .unwrap();
    }

    engine.apply_dispatch_command(DC::Terminate).await.unwrap();

    assert!(
        matches!(
            engine.get_operation_info().unwrap().session_info,
            SessionInfo::NotInitialized
        ),
        "Expected session info to be None after finished dispatch session"
    );
}

#[tokio::test]
async fn cannot_init_dispatch_with_not_existing_id() {
    // given
    let mut engine = {
        let store = common::MockStoreInMemory::new();
        TodorailwayEngine::new(Box::new(store))
    };
    gen_schedule_fixture_2path_1elem_tasks(&mut engine).await;

    type OC = OperationCommand;

    // when
    let result = engine
        .apply_operation_command(OC::InitDispatchSession {
            schedule_id: Uuid::new_v4(), // 存在しないスケジュールIDを使用
        })
        .await;

    // then
    assert!(
        result.is_err(),
        "Expected error when initializing dispatch with non-existing schedule ID"
    );

    assert!(
        matches!(
            engine.get_operation_info().unwrap().session_info,
            SessionInfo::NotInitialized
        ),
        "Expected session info to be None after failed dispatch initialization"
    );
}
