use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};
use todorailway_engine::EngineError;
use tokio::sync::oneshot;
use tracing::Span;
use uuid::Uuid;

pub(crate) struct EngineRequestWithContext {
    pub request: EngineRequest,
    pub span: Span,
}
pub(crate) enum EngineRequest {
    ApplyDispatchCommand {
        command: DispatchCommand,
        command_id: Uuid,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    ApplyOperationCommand {
        command: OperationCommand,
        command_id: Uuid,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
}
