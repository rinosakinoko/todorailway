use todorailway_contracts::{ApiError, DispatchCommand, OperationCommand, OperationInfo};

use todorailway_engine::EngineError;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use crate::{engine::message::EngineRequest, error::TauriError};

pub(crate) struct EngineHandler {
    tx: mpsc::Sender<EngineRequest>,
}
impl EngineHandler {
    pub(crate) fn new(tx: mpsc::Sender<EngineRequest>) -> Self {
        Self { tx }
    }

    pub(crate) async fn apply_dispatch_command(
        &self,
        command: DispatchCommand,
        command_id: Uuid,
    ) -> Result<OperationInfo, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyDispatchCommand {
            command,
            command_id,
            reply_tx,
        };
        self.request_engine_actor(request, reply_rx).await
    }

    pub(crate) async fn apply_operation_command(
        &self,
        command: OperationCommand,
        command_id: Uuid,
    ) -> Result<OperationInfo, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyOperationCommand {
            command,
            command_id,
            reply_tx,
        };
        self.request_engine_actor(request, reply_rx).await
    }

    pub(crate) async fn get_operation_info(&self) -> Result<OperationInfo, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::GetOperationInfo { reply_tx };
        self.request_engine_actor(request, reply_rx).await
    }

    async fn request_engine_actor(
        &self,
        request: EngineRequest,
        reply_rx: oneshot::Receiver<Result<OperationInfo, EngineError>>,
    ) -> Result<OperationInfo, ApiError> {
        if let Err(e) = self.tx.send(request).await {
            let e = TauriError::EngineActorNotFound {
                details: e.to_string(),
            };
            return Err(ApiError::Internal {
                message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                details: Some(e.to_string()),
            });
        }
        match reply_rx.await {
            Ok(result) => result.map_err(Into::into),
            Err(e) => {
                let e = TauriError::EngineActorNotFound {
                    details: e.to_string(),
                };
                Err(ApiError::Internal {
                    message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                    details: Some(e.to_string()),
                })
            }
        }
    }
}
