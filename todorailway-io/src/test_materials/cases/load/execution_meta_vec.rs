use std::vec;

use crate::{
    DispatchPersistOp::UpsertEvents,
    ExecutionState, ScheduleExecutionPersistMetaData, TodorailwayStore,
    test_materials::{IoTestError, TestDataFactory, save_schedule},
};

struct TestExecutionMeta {
    pub schedule_id: &'static str,
    pub schedule_version: u64,
    pub started_at_unix_ms: i64,
    pub finished_at_unix_ms: Option<i64>,
}
pub async fn load_execution_metas_in_range(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given

    let search_start_unix_ms = 100;
    let search_end_unix_ms = 200;
    let included_metas = [
        TestExecutionMeta {
            schedule_id: "test_schedule_1_included",
            schedule_version: 1,
            started_at_unix_ms: 150,
            finished_at_unix_ms: Some(180),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_2_included",
            schedule_version: 1,
            started_at_unix_ms: 80,
            finished_at_unix_ms: Some(180),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_3_included",
            schedule_version: 1,
            started_at_unix_ms: 120,
            finished_at_unix_ms: Some(220),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_4_included",
            schedule_version: 1,
            started_at_unix_ms: 80,
            finished_at_unix_ms: Some(220),
        },
        // Noneのテスト ->
        TestExecutionMeta {
            schedule_id: "test_schedule_5_included",
            schedule_version: 1,
            started_at_unix_ms: 80,
            finished_at_unix_ms: None,
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_6_included",
            schedule_version: 1,
            started_at_unix_ms: 120,
            finished_at_unix_ms: None,
        },
        // Noneのテスト <-
        // 境界値のテスト ->
        TestExecutionMeta {
            schedule_id: "test_schedule_7_included",
            schedule_version: 1,
            started_at_unix_ms: 20,
            finished_at_unix_ms: Some(100),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_8_included",
            schedule_version: 1,
            started_at_unix_ms: 200,
            finished_at_unix_ms: Some(280),
        },
        // 境界値のテスト <-
    ];

    let excluded_metas = [
        TestExecutionMeta {
            schedule_id: "test_schedule_1_excluded",
            schedule_version: 1,
            started_at_unix_ms: 50,
            finished_at_unix_ms: Some(80),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_2_excluded",
            schedule_version: 1,
            started_at_unix_ms: 220,
            finished_at_unix_ms: Some(280),
        },
        // Noneのテスト ->
        TestExecutionMeta {
            schedule_id: "test_schedule_3_excluded",
            schedule_version: 1,
            started_at_unix_ms: 220,
            finished_at_unix_ms: None,
        }, // Noneのテスト <-
        // 境界値のテスト ->
        TestExecutionMeta {
            schedule_id: "test_schedule_4_excluded",
            schedule_version: 1,
            started_at_unix_ms: 20,
            finished_at_unix_ms: Some(99),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_5_excluded",
            schedule_version: 1,
            started_at_unix_ms: 201,
            finished_at_unix_ms: Some(280),
        },
        // 境界値のテスト <-
    ];

    let factory = TestDataFactory::new();
    let metas = included_metas.iter().chain(excluded_metas.iter());
    for meta in metas {
        let schedule = factory.create_schedule(meta.schedule_id, meta.schedule_version);
        let state = if meta.finished_at_unix_ms.is_some() {
            ExecutionState::Completed
        } else {
            ExecutionState::Running
        };
        let meta = ScheduleExecutionPersistMetaData {
            execution_id: format!("test_execution_id_{}", meta.schedule_id),
            schedule_id: meta.schedule_id.to_string(),
            schedule_version: meta.schedule_version,
            operation: UpsertEvents,
            state,
            started_at_unix_ms: meta.started_at_unix_ms,
            finished_at_unix_ms: meta.finished_at_unix_ms,
        };

        save_schedule(store, schedule.clone()).await?;
        store
            .apply_dispatch_persistence_request(meta, vec![])
            .await?;
    }

    // when
    let execution_metas = store
        .load_schedule_execution_meta_vec(search_start_unix_ms, search_end_unix_ms)
        .await?;

    // then

    included_metas.iter().try_for_each(|m| {
        if execution_metas
            .iter()
            .find(|e| e.0.schedule_id == m.schedule_id)
            .is_some()
        {
            Ok(())
        } else {
             Err(IoTestError::AssertionFailed {
            details: format!(
                "Metadata(id: {}, started_at: {}, finished_at: {:?}) was expected to be included in the result, but it was not found. execution_search_start: {}, execution_search_end: {}",
                m.schedule_id, m.started_at_unix_ms, m.finished_at_unix_ms, search_start_unix_ms, search_end_unix_ms
            ),
            source: None,
        })
        }
    })?;

    excluded_metas.iter().try_for_each(|m| {
        if execution_metas
            .iter()
            .find(|e| e.0.schedule_id == m.schedule_id)
            .is_none()
        {
            Ok(())
        } else {
             Err(IoTestError::AssertionFailed {
            details: format!(
                "Metadata(id: {}, started_at: {}, finished_at: {:?}) was expected to be excluded from the result, but it was found. execution_search_start: {}, execution_search_end: {}",
                m.schedule_id, m.started_at_unix_ms, m.finished_at_unix_ms, search_start_unix_ms, search_end_unix_ms
            ),
            source: None,
        })
        }
    })?;

    Ok(())
}

pub async fn load_execution_metas_should_sorted_by_started_at(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given

    let search_start_unix_ms = 100;
    let search_end_unix_ms = 200;
    let original_metas = [
        TestExecutionMeta {
            schedule_id: "test_schedule_1_included",
            schedule_version: 1,
            started_at_unix_ms: 150,
            finished_at_unix_ms: Some(180),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_2_included",
            schedule_version: 1,
            started_at_unix_ms: 81,
            finished_at_unix_ms: Some(180),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_3_included",
            schedule_version: 1,
            started_at_unix_ms: 120,
            finished_at_unix_ms: Some(220),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_4_included",
            schedule_version: 1,
            started_at_unix_ms: 82,
            finished_at_unix_ms: Some(220),
        },
        // Noneのテスト ->
        TestExecutionMeta {
            schedule_id: "test_schedule_5_included",
            schedule_version: 1,
            started_at_unix_ms: 83,
            finished_at_unix_ms: None,
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_6_included",
            schedule_version: 1,
            started_at_unix_ms: 125,
            finished_at_unix_ms: None,
        },
        // Noneのテスト <-
        // 境界値のテスト ->
        TestExecutionMeta {
            schedule_id: "test_schedule_7_included",
            schedule_version: 1,
            started_at_unix_ms: 20,
            finished_at_unix_ms: Some(100),
        },
        TestExecutionMeta {
            schedule_id: "test_schedule_8_included",
            schedule_version: 1,
            started_at_unix_ms: 200,
            finished_at_unix_ms: Some(280),
        },
        // 境界値のテスト <-
    ];

    let factory = TestDataFactory::new();

    for meta in original_metas.iter() {
        let schedule = factory.create_schedule(meta.schedule_id, meta.schedule_version);
        let meta = ScheduleExecutionPersistMetaData {
            execution_id: format!("test_execution_id_{}", meta.schedule_id),
            schedule_id: meta.schedule_id.to_string(),
            schedule_version: meta.schedule_version,
            operation: UpsertEvents,
            state: ExecutionState::Running,
            started_at_unix_ms: meta.started_at_unix_ms,
            finished_at_unix_ms: meta.finished_at_unix_ms,
        };

        save_schedule(store, schedule.clone()).await?;
        store
            .apply_dispatch_persistence_request(meta, vec![])
            .await?;
    }

    // when
    let execution_metas = store
        .load_schedule_execution_meta_vec(search_start_unix_ms, search_end_unix_ms)
        .await?;

    // then
    let mut expected: Vec<&TestExecutionMeta> = original_metas.iter().collect();
    expected.sort_by_key(|m| m.started_at_unix_ms);

    execution_metas
        .iter()
        .zip(expected.iter())
        .try_for_each(|(loaded, original)| {
            if loaded.0.schedule_id == original.schedule_id {
                Ok(())
            } else {
                Err(IoTestError::AssertionFailed {
                    details: format!(
                        "Sort Order Mismatch: Expected schedule_id: {}, but found schedule_id: {}",
                        original.schedule_id, loaded.0.schedule_id
                    ),
                    source: None,
                })
            }
        })?;

    Ok(())
}
