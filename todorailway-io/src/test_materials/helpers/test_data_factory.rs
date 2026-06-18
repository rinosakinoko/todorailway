use chrono::{TimeZone, Utc};

use crate::{
    ActualData, DispatcherSnapshot, IoSchedule,
    test_materials::{
        FullPersistenceRequest, InsertDispatcherSnapshotRequest, UpsertTaskCompletionRequest,
        UpsertTimelineElementActualRequest,
    },
};
#[derive(Debug, Default)]
pub struct TestDataFactory;

impl TestDataFactory {
    pub fn new() -> Self {
        Self
    }

    pub fn base_time() -> i64 {
        Utc.with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
            .unwrap()
            .timestamp_millis()
    }

    pub fn create_schedule(&self) -> IoSchedule {
        IoSchedule {
            id: "test_schedule_id".to_string(),
            version: 1,
            name: "Test Schedule".to_string(),
            note: "Test schedule for unit tests".to_string().into(),
            is_archived: false,
            updated_at: Self::base_time().into(),
            train_paths_json: serde_json::Value::Null.to_string(),
            tasks_json: serde_json::Value::Null.to_string(),
            start_time: Self::base_time(),
        }
    }

    pub fn create_insert_dispatcher_snapshot_request(&self) -> InsertDispatcherSnapshotRequest {
        InsertDispatcherSnapshotRequest {
            schedule_id: "test_schedule_id".to_string(),
            schedule_version: 1,
            snapshot: DispatcherSnapshot {
                schedule_id: "test_schedule_id".to_string(),
                schedule_version: 1,
                state_json: serde_json::Value::Null.to_string(),
            },
        }
    }

    pub fn create_upsert_timeline_element_actual_request(
        &self,
    ) -> UpsertTimelineElementActualRequest {
        UpsertTimelineElementActualRequest {
            schedule_id: "test_schedule_id".to_string(),
            schedule_version: 1,
            timeline_element_id: "test_timeline_element_id".to_string(),
            start_time: Self::base_time(),
            end_time: Self::base_time() + 3600000, // 1 hour later
        }
    }

    pub fn create_upsert_task_completion_actual_request(&self) -> UpsertTaskCompletionRequest {
        UpsertTaskCompletionRequest {
            schedule_id: "test_schedule_id".to_string(),
            schedule_version: 1,
            task_id: "test_task_id".to_string(),
            completed_at: Self::base_time(),
        }
    }

    pub fn create_full_persistence_request(&self) -> FullPersistenceRequest {
        FullPersistenceRequest {
            schedule_id: "test_schedule_id".to_string(),
            schedule_version: 1,
            snapshot: DispatcherSnapshot {
                schedule_id: "test_schedule_id".to_string(),
                schedule_version: 1,
                state_json: serde_json::Value::Null.to_string(),
            },
            actual: ActualData {
                actuals: Vec::new(),
                schedule_id: "test_schedule_id".to_string(),
                schedule_version: 1,
            },
        }
    }
}
