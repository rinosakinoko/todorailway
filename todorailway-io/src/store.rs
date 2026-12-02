use async_trait::async_trait;

use crate::{
    DeleteOpType, ExecutionEvent, IoDraftSchedule, IoDraftScheduleList,
    IoDraftTemplateScheduleForRestore, IoDraftTemplateScheduleList, IoDraftTemplateTrainPath,
    IoDraftTemplateTrainPathList, IoError, IoSchedule, IoScheduleList,
    IoTemplateScheduleForRestore, IoTemplateScheduleList, IoTemplateTrainPath,
    IoTemplateTrainPathList, SaveOpType, ScheduleExecutionPersistMetaData,
    ScheduleExecutionRestoreMetaData, UpsertOpType,
};

#[async_trait]
pub trait TodorailwayStore: Send + Sync + 'static {
    async fn apply_dispatch_persistence_request(
        &self,
        meta: ScheduleExecutionPersistMetaData,
        events: Vec<ExecutionEvent>,
    ) -> Result<(), IoError>;

    async fn save(&self, op_type: SaveOpType) -> Result<(), IoError>;

    async fn upsert(&self, op_type: UpsertOpType) -> Result<(), IoError>;

    async fn delete(&self, op_type: DeleteOpType) -> Result<(), IoError>;

    async fn archive_schedule(
        &self,
        schedule_id: &str,
        schedule_version: Option<u64>,
    ) -> Result<(), IoError>;

    async fn find_draft_id_by_schedule_id(
        &self,
        schedule_id: &str,
    ) -> Result<Option<String>, IoError>;

    async fn find_draft_id_by_template_train_path_id(
        &self,
        template_train_path_id: &str,
    ) -> Result<Option<String>, IoError>;

    async fn load_dispatch_session_init(
        &self,
        schedule_id: &str,
    ) -> Result<ScheduleAndExecutionData, IoError>;

    async fn load_schedule(&self, schedule_id: &str) -> Result<IoSchedule, IoError>;

    async fn load_schedule_force(
        &self,
        schedule_id: &str,
        version: Option<u64>,
    ) -> Result<IoSchedule, IoError>;

    async fn load_template_schedule(
        &self,
        template_schedule_id: &str,
    ) -> Result<IoTemplateScheduleForRestore, IoError>;

    async fn load_template_train_path(
        &self,
        template_train_path_id: &str,
    ) -> Result<IoTemplateTrainPath, IoError>;

    async fn load_draft_schedule(&self, schedule_id: &str) -> Result<IoDraftSchedule, IoError>;

    async fn load_draft_template_schedule(
        &self,
        draft_template_schedule_id: &str,
    ) -> Result<IoDraftTemplateScheduleForRestore, IoError>;

    async fn load_draft_template_train_path(
        &self,
        draft_template_train_path_id: &str,
    ) -> Result<IoDraftTemplateTrainPath, IoError>;

    async fn load_schedule_list(&self) -> Result<IoScheduleList, IoError>;
    async fn load_template_schedule_list(&self) -> Result<IoTemplateScheduleList, IoError>;
    async fn load_template_train_path_list(&self) -> Result<IoTemplateTrainPathList, IoError>;

    async fn load_draft_schedule_list(&self) -> Result<IoDraftScheduleList, IoError>;
    async fn load_draft_template_schedule_list(
        &self,
    ) -> Result<IoDraftTemplateScheduleList, IoError>;
    async fn load_draft_template_train_path_list(
        &self,
    ) -> Result<IoDraftTemplateTrainPathList, IoError>;

    async fn load_schedule_execution_meta_vec(
        &self,
        search_start_time: i64,
        search_end_time: i64,
    ) -> Result<Vec<(ScheduleExecutionRestoreMetaData, IoSchedule)>, IoError>;

    /// Load schedule execution by schedule_id and optional schedule_version.
    /// **If schedule_version is `None`, load the latest version.**
    async fn load_schedule_execution_by_schedule_id(
        &self,
        schedule_id: &str,
        schedule_version: Option<u64>,
    ) -> Result<ScheduleAndExecutionData, IoError>;

    /// Load schedule execution by **execution_id**.
    async fn load_schedule_execution_by_execution_id(
        &self,
        execution_id: &str,
    ) -> Result<
        (
            ScheduleExecutionRestoreMetaData,
            Vec<ExecutionEvent>,
            IoSchedule,
        ),
        IoError,
    >;
}

pub struct ScheduleAndExecutionData {
    pub schedule: IoSchedule,
    pub execution: Option<(ScheduleExecutionRestoreMetaData, Vec<ExecutionEvent>)>,
}
