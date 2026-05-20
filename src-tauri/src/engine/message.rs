use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};
use todorailway_engine::EngineError;
use tokio::sync::oneshot;

pub(crate) enum EngineRequest {
    ApplyDispatchCommand {
        command: DispatchCommand,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    ApplyOperationCommand {
        command: OperationCommand,
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
}
