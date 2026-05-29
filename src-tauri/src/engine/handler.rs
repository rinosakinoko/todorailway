use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};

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
        command_id: Uuid,
        span: Span,
    ) -> Result<OperationInfo, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyDispatchCommand {
            command,
            command_id,
            reply_tx,
        };
        let with_context = EngineRequestWithContext { request, span };
        self.request_engine_actor(with_context, reply_rx).await
    }

    pub(crate) async fn apply_operation_command(
        &self,
        command: OperationCommand,
        command_id: Uuid,
        span: Span,
    ) -> Result<OperationInfo, BackendError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyOperationCommand {
            command,
            command_id,
            reply_tx,
        };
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

    async fn request_engine_actor(
        &self,
        request: EngineRequestWithContext,
        reply_rx: oneshot::Receiver<Result<OperationInfo, EngineError>>,
    ) -> Result<OperationInfo, BackendError> {
        if let Err(e) = self.tx.send(request).await {
            let e = BackendError::EngineActorNotFound {
                details: e.to_string(),
            };
            return Err(BackendError::EngineActorNotFound {
                details: e.to_string(),
            });
        }
        match reply_rx.await {
            Ok(result) => result.map_err(Into::into),
            Err(e) => {
                let e = BackendError::EngineActorNotFound {
                    details: e.to_string(),
                };
                Err(BackendError::EngineActorNotFound {
                    details: e.to_string(),
                })
            }
        }
    }
}
