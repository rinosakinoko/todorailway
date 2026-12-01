use crate::{
    DispatchPersistOp::UpsertEvents,
    ExecutionEvent, ExecutionEventType, ExecutionState, ScheduleAndExecutionData,
    ScheduleExecutionPersistMetaData, TodorailwayStore,
    test_materials::{IoTestError, TestDataFactory, save_schedule},
};

const TEST_SCHEDULE_ID: &str = "test_schedule_id";
const TEST_SCHEDULE_VERSION: u64 = 1;

pub async fn persist_2_events(store: &impl TodorailwayStore) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let meta = ScheduleExecutionPersistMetaData {
        execution_id: "test_execution_id".to_string(),
        schedule_id: TEST_SCHEDULE_ID.to_string(),
        schedule_version: TEST_SCHEDULE_VERSION,
        operation: UpsertEvents,
        state: ExecutionState::Running,
        started_at_unix_ms: 0,
        finished_at_unix_ms: None,
    };
    let events = vec![
        ExecutionEvent {
            event_id: "test_event_id_1".to_string(),
            occurred_at_unix_ms: 0,
            event_type: ExecutionEventType::SegmentStart {
                train_path_id: "test_train_path_id_1".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
        },
        ExecutionEvent {
            event_id: "test_event_id_2".to_string(),
            occurred_at_unix_ms: 0,
            event_type: ExecutionEventType::BufferStart {
                train_path_id: "test_train_path_id_1".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
        },
    ];

    save_schedule(store, schedule.clone()).await?;

    // when
    store
        .apply_dispatch_persistence_request(meta, events)
        .await?;

    // then
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await?;
    match result {
        ScheduleAndExecutionData{execution,..} if execution.is_some()  => Ok(()),
        _ => Err(IoTestError::AssertionFailed {
            details: "2つのイベントを保存した場合、実行データが存在するはずだが、異なる結果が返された = 保存処理に不具合の可能性".to_string(),
            source: None,
        }),
    }
}

pub async fn keep_event_sequence_even_occurred_at_same(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let factory = TestDataFactory::new();
    let schedule = factory.create_schedule(TEST_SCHEDULE_ID, TEST_SCHEDULE_VERSION);
    let meta = ScheduleExecutionPersistMetaData {
        execution_id: "test_execution_id".to_string(),
        schedule_id: TEST_SCHEDULE_ID.to_string(),
        schedule_version: TEST_SCHEDULE_VERSION,
        operation: UpsertEvents,
        state: ExecutionState::Running,
        started_at_unix_ms: 0,
        finished_at_unix_ms: None,
    };
    let occurred_at_unix_ms = 1000;
    let events = vec![
        ExecutionEvent {
            event_id: "test_event_id_1".to_string(),
            occurred_at_unix_ms,
            event_type: ExecutionEventType::SegmentStart {
                train_path_id: "test_train_path_id_1".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
        },
        ExecutionEvent {
            event_id: "test_event_id_2".to_string(),
            occurred_at_unix_ms,
            event_type: ExecutionEventType::BufferStart {
                train_path_id: "test_train_path_id_1".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
        },
        ExecutionEvent {
            event_id: "test_event_id_3".to_string(),
            occurred_at_unix_ms,
            event_type: ExecutionEventType::BufferStart {
                train_path_id: "test_train_path_id_1".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
        },
        ExecutionEvent {
            event_id: "test_event_id_4".to_string(),
            occurred_at_unix_ms,
            event_type: ExecutionEventType::BufferStart {
                train_path_id: "test_train_path_id_1".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
        },
    ];

    save_schedule(store, schedule.clone()).await?;

    // when
    store
        .apply_dispatch_persistence_request(meta, events.clone())
        .await?;

    // then
    let result = store.load_dispatch_session_init(TEST_SCHEDULE_ID).await?;
    result
        .execution
        .unwrap()
        .1
        .iter()
        .zip(events)
        .try_for_each(|(loaded, original)| {
            if loaded != &original {
                return Err(IoTestError::AssertionFailed {
                    details:format!(
                        "保存したイベントと読み込んだイベントの順序が一致しません。保存: {:?}, 読み込み: {:?}",
                        original, loaded
                    ),
                    source: None,
                });
            }
            Ok(())
        })
}
