use todorailway_contracts::{DispatchCommand, EditCommand, OperationCommand, OperationInfo};
use todorailway_engine::EngineError;
use tokio::sync::oneshot;
use tracing::Span;

pub(crate) struct EngineRequestWithContext {
    pub request: EngineRequest,
    pub span: Span,
}
pub(crate) enum EngineRequest {
    ApplyDispatchCommand {
        command: DispatchCommand,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    ApplyOperationCommand {
        command: OperationCommand,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    ApplyEditCommand {
        command: EditCommand,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
}
