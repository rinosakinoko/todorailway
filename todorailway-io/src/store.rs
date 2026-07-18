use async_trait::async_trait;

use crate::{
    DispatchPersistenceRequest, EditPersistenceRequest, IoDraftSchedule, IoDraftTemplateSchedule,
    IoDraftTemplateTrainPath, IoError, IoSchedule, IoTemplateSchedule, IoTemplateTrainPath,
    RestoreTriplet,
};

#[async_trait]
pub trait TodorailwayStore: Send + Sync + 'static {
    async fn apply_dispatch_persistence_request(
        &self,
        request: DispatchPersistenceRequest,
    ) -> Result<(), IoError>;

    async fn apply_edit_persistence_request(
        &self,
        request: EditPersistenceRequest,
    ) -> Result<(), IoError>;

    async fn load_next_available_dispatch_session_init(
        &self,
    ) -> Result<DispatchSessionInitData, IoError>;

    async fn archive_schedule(
        &self,
        schedule_id: &str,
        schedule_version: u64,
    ) -> Result<(), IoError>;

    async fn load_schedule(&self, schedule_id: &str) -> Result<IoSchedule, IoError>;

    async fn load_schedule_force(
        &self,
        schedule_id: &str,
        version: u64,
    ) -> Result<IoSchedule, IoError>;

    async fn load_template_schedule(
        &self,
        schedule_id: &str,
    ) -> Result<IoTemplateSchedule, IoError>;

    async fn load_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoTemplateTrainPath, IoError>;

    async fn load_draft_schedule(
        &self,
        schedule_id: &str,
        schedule_version: u64,
    ) -> Result<IoDraftSchedule, IoError>;

    async fn load_draft_template_schedule(
        &self,
        schedule_id: &str,
    ) -> Result<IoDraftTemplateSchedule, IoError>;

    async fn load_draft_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoDraftTemplateTrainPath, IoError>;
}

pub enum DispatchSessionInitData {
    NoSchedule,
    ScheduleWithoutRestoration(IoSchedule),
    Restorable(RestoreTriplet),
}
