use crate::{
    DispatchPersistOp::UpsertEvents,
    ExecutionEvent, ExecutionEventType, ExecutionState, ScheduleExecutionPersistMetaData,
    TodorailwayStore,
    test_materials::{IoTestError, TestDataFactory, save_schedule},
};

pub async fn load_all_execution_events_by_execution_id(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    let factory = TestDataFactory::new();

    let schedule_id = "test_schedule_1";
    let schedule_version = 1;
    let schedule = factory.create_schedule(schedule_id, schedule_version);

    let meta = ScheduleExecutionPersistMetaData {
        execution_id: format!("test_execution_id_{}", schedule_id),
        schedule_id: schedule_id.to_string(),
        schedule_version,
        operation: UpsertEvents,
        state: ExecutionState::Completed,
        started_at_unix_ms: 100,
        finished_at_unix_ms: Some(200),
    };

    let original_events = [
        ExecutionEvent {
            event_id: "event_1".to_string(),
            event_type: ExecutionEventType::SegmentStart {
                train_path_id: "test_train_path_id".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
            occurred_at_unix_ms: meta
                .finished_at_unix_ms
                .unwrap_or(meta.started_at_unix_ms + 10),
        },
        ExecutionEvent {
            event_id: "event_2".to_string(),
            event_type: ExecutionEventType::BufferStart {
                train_path_id: "test_train_path_id".to_string(),
                timeline_element_id: "test_timeline_element_id_1".to_string(),
            },
            occurred_at_unix_ms: meta
                .finished_at_unix_ms
                .unwrap_or(meta.started_at_unix_ms + 20),
        },
        ExecutionEvent {
            event_id: "event_3".to_string(),
            event_type: ExecutionEventType::Pause,
            occurred_at_unix_ms: meta
                .finished_at_unix_ms
                .unwrap_or(meta.started_at_unix_ms + 22),
        },
        ExecutionEvent {
            event_id: "event_4".to_string(),
            event_type: ExecutionEventType::Resume,
            occurred_at_unix_ms: meta
                .finished_at_unix_ms
                .unwrap_or(meta.started_at_unix_ms + 28),
        },
        ExecutionEvent {
            event_id: "event_5".to_string(),
            event_type: ExecutionEventType::SegmentStart {
                train_path_id: "test_train_path_id".to_string(),
                timeline_element_id: "test_timeline_element_id_2".to_string(),
            },
            occurred_at_unix_ms: meta
                .finished_at_unix_ms
                .unwrap_or(meta.started_at_unix_ms + 30),
        },
        ExecutionEvent {
            event_id: "event_6".to_string(),
            event_type: ExecutionEventType::BufferStart {
                train_path_id: "test_train_path_id".to_string(),
                timeline_element_id: "test_timeline_element_id_2".to_string(),
            },
            occurred_at_unix_ms: meta
                .finished_at_unix_ms
                .unwrap_or(meta.started_at_unix_ms + 40),
        },
    ];

    save_schedule(store, schedule.clone()).await?;
    store
        .apply_dispatch_persistence_request(meta.clone(), original_events.clone().to_vec())
        .await?;

    // when
    let (_, loaded_events, _) = store
        .load_schedule_execution_by_execution_id(meta.execution_id.as_str())
        .await?;

    // then
    original_events
        .into_iter()
        .zip(loaded_events)
        .try_for_each(|(original, loaded)| {
            if original.event_id != loaded.event_id {
                return Err(IoTestError::AssertionFailed {
                    details: format!("Expected event: {:?}, but got: {:?}", original, loaded),
                    source: None,
                });
            }
            Ok(())
        })?;

    Ok(())
}
