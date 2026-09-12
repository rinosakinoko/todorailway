use todorailway_contracts::{
    DispatchCommand, DraftScheduleDatabaseCommand, DraftScheduleList,
    DraftTemplateScheduleDatabaseCommand, DraftTemplateScheduleList,
    DraftTemplateTrainPathDatabaseCommand, DraftTemplateTrainPathList, EditCommand,
    OperationCommand, OperationInfo, ScheduleDatabaseCommand, ScheduleList,
    TemplateScheduleDatabaseCommand, TemplateScheduleList, TemplateTrainPathDatabaseCommand,
    TemplateTrainPathList,
};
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
    ApplyScheduleDatabaseCommand {
        command: ScheduleDatabaseCommand,
        reply_tx: oneshot::Sender<Result<ScheduleList, EngineError>>,
    },
    ApplyTemplateScheduleDatabaseCommand {
        command: TemplateScheduleDatabaseCommand,
        reply_tx: oneshot::Sender<Result<TemplateScheduleList, EngineError>>,
    },
    ApplyTemplateTrainPathDatabaseCommand {
        command: TemplateTrainPathDatabaseCommand,
        reply_tx: oneshot::Sender<Result<TemplateTrainPathList, EngineError>>,
    },

    ApplyDraftScheduleDatabaseCommand {
        command: DraftScheduleDatabaseCommand,
        reply_tx: oneshot::Sender<Result<DraftScheduleList, EngineError>>,
    },
    ApplyDraftTemplateScheduleDatabaseCommand {
        command: DraftTemplateScheduleDatabaseCommand,
        reply_tx: oneshot::Sender<Result<DraftTemplateScheduleList, EngineError>>,
    },

    ApplyDraftTemplateTrainPathDatabaseCommand {
        command: DraftTemplateTrainPathDatabaseCommand,
        reply_tx: oneshot::Sender<Result<DraftTemplateTrainPathList, EngineError>>,
    },

    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
}
