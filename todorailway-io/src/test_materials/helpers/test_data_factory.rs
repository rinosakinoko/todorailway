use crate::{
    ActualData, DispatcherSnapshot, IoDraftSchedule, IoDraftTemplateScheduleForPersistence,
    IoDraftTemplateScheduleForRestore, IoDraftTemplateTrainPath, IoSchedule,
    IoTemplateScheduleForPersistence, IoTemplateScheduleForRestore, IoTemplateTrainPath,
    test_materials::{
        FullPersistenceRequest, InsertDispatcherSnapshotRequest, UpsertTaskCompletionRequest,
        UpsertTimelineElementActualRequest,
    },
};
use chrono::{NaiveTime, TimeZone, Utc};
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
            cached_duration_ms: 3600000, // 1 hour in milliseconds
            train_paths_json: serde_json::Value::Null.to_string(),
            tasks_json: serde_json::Value::Null.to_string(),
            start_time: Self::base_time(),
        }
    }
    pub fn create_template_schedule(
        &self,
        id: &'static str,
        start_time: NaiveTime,
    ) -> IoTemplateScheduleForRestore {
        IoTemplateScheduleForRestore {
            id: id.to_string(),
            name: "Test Template Schedule".to_string(),
            note: "Test template schedule for unit tests".to_string().into(),
            train_paths: Vec::new(),
            start_time: start_time.to_string(),
            cached_duration_ms: 3600000, // 1 hour in milliseconds
        }
    }
    pub fn create_template_schedule_for_persistence(
        &self,
        id: &'static str,
        start_time: NaiveTime,
    ) -> IoTemplateScheduleForPersistence {
        IoTemplateScheduleForPersistence {
            id: id.to_string(),
            name: "Test Template Schedule".to_string(),
            note: "Test template schedule for unit tests".to_string().into(),
            train_paths: Vec::new(),
            start_time: start_time.to_string(),
            cached_duration_ms: 3600000, // 1 hour in milliseconds
        }
    }

    pub fn create_template_train_path(&self, id: &'static str) -> IoTemplateTrainPath {
        IoTemplateTrainPath {
            id: id.to_string(),
            name: "Test Template Train Path".to_string(),
            train_type: "Test Type".to_string(),
            timeline_elements_json: serde_json::Value::Null.to_string(),
            cached_duration_ms: 3600000, // 1 hour in milliseconds
        }
    }

    pub fn create_draft_schedule(&self, draft_id: &'static str, version: u64) -> IoDraftSchedule {
        IoDraftSchedule {
            draft_id: draft_id.to_string(),
            id_source: format!("template_id_{}", draft_id),
            version,
            name: "Test Draft Schedule".to_string().into(),
            note: "Test draft schedule for unit tests".to_string().into(),
            is_archived: None,
            train_paths_json: serde_json::Value::Null.to_string(),
            tasks_json: serde_json::Value::Null.to_string(),
            start_time: Self::base_time(),
        }
    }

    pub fn create_draft_template_schedule(
        &self,
        draft_id: &'static str,
        start_time: NaiveTime,
    ) -> IoDraftTemplateScheduleForRestore {
        IoDraftTemplateScheduleForRestore {
            draft_id: draft_id.to_string(),
            id_source: format!("template_id_{}", draft_id),
            name: "Test Draft Template Schedule".to_string().into(),
            note: "Test draft template schedule for unit tests"
                .to_string()
                .into(),
            train_paths: Vec::new(),
            start_time: start_time.to_string().into(),
        }
    }

    pub fn create_draft_template_schedule_for_persistence(
        &self,
        draft_id: &'static str,
        start_time: NaiveTime,
    ) -> IoDraftTemplateScheduleForPersistence {
        IoDraftTemplateScheduleForPersistence {
            id_source: format!("template_id_{}", draft_id),
            draft_id: draft_id.to_string(),
            name: "Test Draft Template Schedule".to_string().into(),
            note: "Test draft template schedule for unit tests"
                .to_string()
                .into(),
            train_paths: Vec::new(),
            start_time: start_time.to_string().into(),
        }
    }

    pub fn create_draft_template_train_path(
        &self,
        draft_id: &'static str,
    ) -> IoDraftTemplateTrainPath {
        IoDraftTemplateTrainPath {
            draft_id: draft_id.to_string(),
            id_source: format!("template_id_{}", draft_id),
            name: "Test Draft Template Train Path".to_string().into(),
            train_type: "Test Type".to_string().into(),
            timeline_elements_json: serde_json::Value::Null.to_string(),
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
            state_json: serde_json::Value::Null.to_string(),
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
