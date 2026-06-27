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

    pub fn base_time_plus_minutes(minutes: i64) -> i64 {
        //                            秒　　ミリ秒
        Self::base_time() + minutes * 60 * 1000
    }

    pub fn base_time_plus_hours(hours: i64) -> i64 {
        //                          分   秒   ミリ秒
        Self::base_time() + hours * 60 * 60 * 1000
    }

    pub fn create_schedule(&self, id: &'static str, version: u64) -> IoSchedule {
        IoSchedule {
            id: id.to_string(),
            version,
            name: "Test Schedule".to_string(),
            note: "Test schedule for unit tests".to_string().into(),
            is_archived: false,
            updated_at: Self::base_time().into(),
            train_paths_json: serde_json::Value::Null.to_string(),
            tasks_json: serde_json::Value::Null.to_string(),
            start_time: Self::base_time(),
        }
    }

    pub fn create_insert_dispatcher_snapshot_request(
        &self,
        schedule_id: &'static str,
        schedule_version: u64,
    ) -> InsertDispatcherSnapshotRequest {
        InsertDispatcherSnapshotRequest {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            snapshot: DispatcherSnapshot {
                schedule_id: schedule_id.to_string(),
                schedule_version,
                state_json: serde_json::Value::Null.to_string(),
            },
        }
    }

    pub fn create_upsert_timeline_element_actual_request(
        &self,
        schedule_id: &'static str,
        schedule_version: u64,
    ) -> UpsertTimelineElementActualRequest {
        UpsertTimelineElementActualRequest {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            timeline_element_id: "test_timeline_element_id".to_string(),
            start_time: Self::base_time(),
            end_time: Self::base_time_plus_hours(1),
        }
    }

    pub fn create_upsert_task_completion_actual_request(
        &self,
        schedule_id: &'static str,
        schedule_version: u64,
    ) -> UpsertTaskCompletionRequest {
        UpsertTaskCompletionRequest {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            task_id: "test_task_id".to_string(),
            completed_at: Self::base_time(),
        }
    }

    pub fn create_full_persistence_request(
        &self,
        schedule_id: &'static str,
        schedule_version: u64,
    ) -> FullPersistenceRequest {
        FullPersistenceRequest {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            snapshot: DispatcherSnapshot {
                schedule_id: schedule_id.to_string(),
                schedule_version,
                state_json: serde_json::Value::Null.to_string(),
            },
            actual: ActualData {
                actuals: Vec::new(),
                schedule_id: schedule_id.to_string(),
                schedule_version,
            },
        }
    }
}

pub trait IoScheduleEditor {
    fn id(&mut self, id: &'static str) -> IoSchedule;
    fn version(&mut self, version: u64) -> IoSchedule;
    fn name(&mut self, name: &'static str) -> IoSchedule;
    fn note(&mut self, note: &'static str) -> IoSchedule;
    fn is_archived(&mut self, is_archived: bool) -> IoSchedule;
    fn updated_at(&mut self, updated_at: i64) -> IoSchedule;
    fn train_paths_json(&mut self, train_paths_json: &'static str) -> IoSchedule;
    fn tasks_json(&mut self, tasks_json: &'static str) -> IoSchedule;
    fn start_time(&mut self, start_time: i64) -> IoSchedule;
}

impl IoScheduleEditor for IoSchedule {
    fn id(&mut self, id: &'static str) -> IoSchedule {
        self.id = id.to_string();
        self.clone()
    }

    fn version(&mut self, version: u64) -> IoSchedule {
        self.version = version;
        self.clone()
    }

    fn name(&mut self, name: &'static str) -> IoSchedule {
        self.name = name.to_string();
        self.clone()
    }

    fn note(&mut self, note: &'static str) -> IoSchedule {
        self.note = note.to_string().into();
        self.clone()
    }

    fn is_archived(&mut self, is_archived: bool) -> IoSchedule {
        self.is_archived = is_archived;
        self.clone()
    }

    fn updated_at(&mut self, updated_at: i64) -> IoSchedule {
        self.updated_at = updated_at.into();
        self.clone()
    }

    fn train_paths_json(&mut self, train_paths_json: &'static str) -> IoSchedule {
        self.train_paths_json = train_paths_json.to_string();
        self.clone()
    }

    fn tasks_json(&mut self, tasks_json: &'static str) -> IoSchedule {
        self.tasks_json = tasks_json.to_string();
        self.clone()
    }

    fn start_time(&mut self, start_time: i64) -> IoSchedule {
        self.start_time = start_time;
        self.clone()
    }
}
