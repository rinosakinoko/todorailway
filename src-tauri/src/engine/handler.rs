use todorailway_contracts::{
    DispatchCommand, EditCommand, OperationCommand, OperationInfo, ScheduleDatabaseCommand,
    ScheduleList, SerializableUtc, TemplateScheduleDatabaseCommand, TemplateScheduleList,
    TemplateTrainPathDatabaseCommand, TemplateTrainPathList,
};

use todorailway_engine::EngineError;
use tokio::sync::{mpsc, oneshot};
use tracing::Span;
use uuid::Uuid;

use crate::{
    engine::message::{EngineRequest, EngineRequestWithContext},
    error::BackendError,
};

pub(crate) struct EngineHandler {
    tx: mpsc::Sender<EngineRequestWithContext>,
}
impl EngineHandler {
    pub(crate) fn new(tx: mpsc::Sender<EngineRequestWithContext>) -> Self {
        Self { tx }
    }

    pub(crate) async fn apply_dispatch_command(
        &self,
        command: DispatchCommand,
        span: Span,
    ) -> Result<OperationInfo, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyDispatchCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_operation_command(
        &self,
        command: OperationCommand,
        span: Span,
    ) -> Result<OperationInfo, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyOperationCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_edit_command(
        &self,
        command: EditCommand,
        span: Span,
    ) -> Result<OperationInfo, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyEditCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn get_operation_info(
        &self,
        span: Span,
    ) -> Result<OperationInfo, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::GetOperationInfo { reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_schedule_database_command(
        &self,
        command: ScheduleDatabaseCommand,

        span: Span,
    ) -> Result<ScheduleList, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyScheduleDatabaseCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_template_schedule_database_command(
        &self,
        command: TemplateScheduleDatabaseCommand,
        span: Span,
    ) -> Result<TemplateScheduleList, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyTemplateScheduleDatabaseCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_template_train_path_database_command(
        &self,
        command: TemplateTrainPathDatabaseCommand,
        span: Span,
    ) -> Result<TemplateTrainPathList, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyTemplateTrainPathDatabaseCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_draft_schedule_database_command(
        &self,
        command: todorailway_contracts::DraftScheduleDatabaseCommand,
        span: Span,
    ) -> Result<todorailway_contracts::DraftScheduleList, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyDraftScheduleDatabaseCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_draft_template_schedule_database_command(
        &self,
        command: todorailway_contracts::DraftTemplateScheduleDatabaseCommand,
        span: Span,
    ) -> Result<todorailway_contracts::DraftTemplateScheduleList, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request =
            EngineRequest::ApplyDraftTemplateScheduleDatabaseCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_draft_template_train_path_database_command(
        &self,
        command: todorailway_contracts::DraftTemplateTrainPathDatabaseCommand,
        span: Span,
    ) -> Result<todorailway_contracts::DraftTemplateTrainPathList, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request =
            EngineRequest::ApplyDraftTemplateTrainPathDatabaseCommand { command, reply_tx };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_schedule(
        &self,
        schedule_id: Uuid,
        span: Span,
    ) -> Result<todorailway_contracts::ScheduleView, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadSchedule {
            schedule_id,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_draft_schedule(
        &self,
        draft_schedule_id: Uuid,
        span: Span,
    ) -> Result<todorailway_contracts::DraftScheduleView, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadDraftSchedule {
            draft_schedule_id,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_template_train_path(
        &self,
        template_train_path_id: Uuid,
        span: Span,
    ) -> Result<todorailway_contracts::TemplateTrainPathView, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadTemplateTrainPath {
            template_train_path_id,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_draft_template_train_path(
        &self,
        draft_template_train_path_id: Uuid,
        span: Span,
    ) -> Result<todorailway_contracts::DraftTemplateTrainPathView, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadDraftTemplateTrainPath {
            draft_template_train_path_id,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_execution_meta_vec(
        &self,
        search_start_unix_ms: SerializableUtc,
        search_end_unix_ms: SerializableUtc,
        span: Span,
    ) -> Result<
        Vec<(
            todorailway_contracts::ScheduleExecutionView,
            todorailway_contracts::ScheduleView,
        )>,
        BackendError,
    > {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadExecutionMetaVec {
            reply_tx,
            search_start_unix_ms,
            search_end_unix_ms,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_execution_by_execution_id(
        &self,
        execution_id: Uuid,
        span: Span,
    ) -> Result<
        (
            todorailway_contracts::ScheduleExecutionView,
            Vec<todorailway_contracts::ScheduleExecutionEvent>,
            todorailway_contracts::ScheduleView,
        ),
        BackendError,
    > {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadExecutionByExecutionId {
            execution_id,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn load_execution_by_schedule_id(
        &self,
        schedule_id: Uuid,
        schedule_version: Option<u64>,
        span: Span,
    ) -> Result<todorailway_contracts::ScheduleAndExecution, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::LoadExecutionByScheduleId {
            schedule_id,
            schedule_version,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    async fn request_engine_actor<T>(
        &self,
        request: EngineRequestWithContext,
        reply_rx: oneshot::Receiver<Result<T, EngineError>>,
    ) -> Result<T, BackendError> {
        if let Err(e) = self.tx.send(request).await {
            return Err(BackendError::EngineUnavailable(Box::new(e)));
        }
        match reply_rx.await {
            Ok(result) => result.map_err(Into::into),
            Err(e) => Err(BackendError::EngineUnavailable(Box::new(e))),
        }
    }
}
