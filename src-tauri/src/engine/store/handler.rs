use todorailway_io::{
    DeleteOpType, ExecutionEvent, IoDraftSchedule, IoDraftScheduleList,
    IoDraftTemplateScheduleForRestore, IoDraftTemplateScheduleList, IoDraftTemplateTrainPath,
    IoDraftTemplateTrainPathList, IoError, IoErrorKind, IoOp, IoOpTarget, IoSchedule,
    IoScheduleList, IoTemplateScheduleForRestore, IoTemplateScheduleList, IoTemplateTrainPath,
    IoTemplateTrainPathList, SaveOpType, ScheduleAndExecutionData,
    ScheduleExecutionPersistMetaData, ScheduleExecutionRestoreMetaData, TodorailwayStore,
    UpsertOpType,
};

use tokio::sync::{mpsc, oneshot};

use crate::engine::store::{error::BackendStoreError, message::StoreRequest};

#[derive(Clone)]
pub struct StoreHandler {
    tx: mpsc::Sender<StoreRequest>,
}

#[async_trait::async_trait]
impl TodorailwayStore for StoreHandler {
    async fn apply_dispatch_persistence_request(
        &self,
        meta: ScheduleExecutionPersistMetaData,
        events: Vec<ExecutionEvent>,
    ) -> Result<(), IoError> {
        let req_gen = |res_tx| StoreRequest::ApplyDispatchPersistenceRequest {
            meta,
            events,
            res_tx,
        };

        let io_op = IoOp::Persistence;

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn save(&self, op_type: SaveOpType) -> Result<(), IoError> {
        let io_op = (&op_type).into();
        let req_gen = |res_tx| StoreRequest::Save { op_type, res_tx };
        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn upsert(&self, op_type: UpsertOpType) -> Result<(), IoError> {
        let io_op = (&op_type).into();
        let req_gen = |res_tx| StoreRequest::Upsert { op_type, res_tx };
        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn delete(&self, op_type: DeleteOpType) -> Result<(), IoError> {
        let io_op = (&op_type).into();
        let req_gen = |res_tx| StoreRequest::Delete { op_type, res_tx };
        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn archive_schedule(
        &self,
        schedule_id: &str,
        schedule_version: Option<u64>,
    ) -> Result<(), IoError> {
        let req_gen = |res_tx| StoreRequest::ArchiveSchedule {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            res_tx,
        };

        let io_op = IoOp::Archive;

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn find_draft_id_by_schedule_id(
        &self,
        schedule_id: &str,
    ) -> Result<Option<String>, IoError> {
        let req_gen = |res_tx| StoreRequest::FindDraftIdByScheduleId {
            schedule_id: schedule_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Inspect;

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }
    async fn find_draft_id_by_template_train_path_id(
        &self,
        template_train_path_id: &str,
    ) -> Result<Option<String>, IoError> {
        let req_gen = |res_tx| StoreRequest::FindDraftIdByTemplateTrainPathId {
            template_train_path_id: template_train_path_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Inspect;

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_dispatch_session_init(
        &self,
        schedule_id: &str,
    ) -> Result<ScheduleAndExecutionData, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDispatchSessionInit {
            schedule_id: schedule_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::Schedule);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_schedule(&self, schedule_id: &str) -> Result<IoSchedule, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadSchedule {
            schedule_id: schedule_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::Schedule);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_schedule_force(
        &self,
        schedule_id: &str,
        version: Option<u64>,
    ) -> Result<IoSchedule, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadScheduleForce {
            schedule_id: schedule_id.to_string(),
            version,
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::Schedule);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_template_schedule(
        &self,
        schedule_id: &str,
    ) -> Result<IoTemplateScheduleForRestore, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadTemplateSchedule {
            template_schedule_id: schedule_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::TemplateSchedule);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoTemplateTrainPath, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadTemplateTrainPath {
            template_train_path_id: train_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::TemplateTrainPath);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_draft_schedule(&self, schedule_id: &str) -> Result<IoDraftSchedule, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDraftSchedule {
            draft_schedule_id: schedule_id.to_string(),
            res_tx,
        };
        let io_op = IoOp::Load(IoOpTarget::DraftSchedule);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_draft_template_schedule(
        &self,
        schedule_id: &str,
    ) -> Result<IoDraftTemplateScheduleForRestore, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDraftTemplateSchedule {
            draft_template_schedule_id: schedule_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::DraftTemplateSchedule);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_draft_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoDraftTemplateTrainPath, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDraftTemplateTrainPath {
            draft_template_train_path_id: train_id.to_string(),
            res_tx,
        };

        let io_op = IoOp::Load(IoOpTarget::DraftTemplateTrainPath);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_schedule_list(&self) -> Result<IoScheduleList, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadScheduleList { res_tx };
        let io_op = IoOp::Load(IoOpTarget::ScheduleList);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_template_schedule_list(&self) -> Result<IoTemplateScheduleList, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadTemplateScheduleList { res_tx };
        let io_op = IoOp::Load(IoOpTarget::TemplateScheduleList);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_template_train_path_list(&self) -> Result<IoTemplateTrainPathList, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadTemplateTrainPathList { res_tx };
        let io_op = IoOp::Load(IoOpTarget::TemplateTrainPathList);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_draft_schedule_list(&self) -> Result<IoDraftScheduleList, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDraftScheduleList { res_tx };
        let io_op = IoOp::Load(IoOpTarget::DraftScheduleList);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_draft_template_schedule_list(
        &self,
    ) -> Result<IoDraftTemplateScheduleList, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDraftTemplateScheduleList { res_tx };
        let io_op = IoOp::Load(IoOpTarget::DraftTemplateScheduleList);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_draft_template_train_path_list(
        &self,
    ) -> Result<IoDraftTemplateTrainPathList, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadDraftTemplateTrainPathList { res_tx };
        let io_op = IoOp::Load(IoOpTarget::DraftTemplateTrainPathList);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_schedule_execution_meta_vec(
        &self,
        search_start_time: i64,
        search_end_time: i64,
    ) -> Result<Vec<(ScheduleExecutionRestoreMetaData, IoSchedule)>, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadExecutionMetaVec {
            search_start_time,
            search_end_time,
            res_tx,
        };
        let io_op = IoOp::Load(IoOpTarget::Execution);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

    async fn load_schedule_execution_by_schedule_id(
        &self,
        schedule_id: &str,
        schedule_version: Option<u64>,
    ) -> Result<ScheduleAndExecutionData, IoError> {
        let req_gen = |res_tx| StoreRequest::LoadScheduleExecutionByScheduleId {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            res_tx,
        };
        let io_op = IoOp::Load(IoOpTarget::ScheduleAndExecutionData);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }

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
    > {
        let req_gen = |res_tx| StoreRequest::LoadScheduleExecutionByExecutionId {
            execution_id: execution_id.to_string(),
            res_tx,
        };
        let io_op = IoOp::Load(IoOpTarget::Execution);

        request_store_actor(self.tx.clone(), req_gen, io_op).await
    }
}

impl StoreHandler {
    pub(crate) fn new(tx: mpsc::Sender<StoreRequest>) -> Self {
        Self { tx }
    }
}

async fn request_store_actor<T, F>(
    req_tx: mpsc::Sender<StoreRequest>,
    request_gen: F,
    op: IoOp,
) -> Result<T, IoError>
where
    F: FnOnce(oneshot::Sender<Result<T, IoError>>) -> StoreRequest,
{
    // Actorからの返信チャンネル
    let (res_tx, res_rx) = oneshot::channel();

    // リクエストを外部から注入
    let request = request_gen(res_tx);

    // リクエストをActorに送信
    if let Err(e) = req_tx.send(request).await {
        let e = BackendStoreError::StoreUnavailable(Box::new(e));

        return Err(internal_io_error(e, op));
    }

    // Actorからの返信を待つ
    match res_rx.await {
        Ok(result) => result,
        Err(e) => {
            let e = BackendStoreError::StoreUnavailable(Box::new(e));
            Err(internal_io_error(e, op))
        }
    }
}

fn internal_io_error(e: impl std::error::Error + Send + Sync + 'static, op: IoOp) -> IoError {
    IoError {
        op,
        kind: IoErrorKind::Internal {
            source: Some(Box::new(e)),
            details: None,
        },
    }
}
