use todorailway_contracts::{
    DispatchCommand, DraftScheduleDatabaseCommand, DraftScheduleList,
    DraftTemplateScheduleDatabaseCommand, DraftTemplateScheduleList,
    DraftTemplateTrainPathDatabaseCommand, DraftTemplateTrainPathList, EditCommand,
    OperationCommand, OperationInfo, ScheduleAndExecutionSet, ScheduleDatabaseCommand,
    ScheduleList, SerializableUtc, TemplateScheduleDatabaseCommand, TemplateScheduleList,
    TemplateTrainPathDatabaseCommand, TemplateTrainPathList,
};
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

    LoadSchedule {
        schedule_id: Uuid,
        reply_tx: oneshot::Sender<Result<todorailway_contracts::ScheduleView, EngineError>>,
    },

    LoadDraftSchedule {
        draft_schedule_id: Uuid,
        reply_tx: oneshot::Sender<Result<todorailway_contracts::DraftScheduleView, EngineError>>,
    },

    LoadTemplateTrainPath {
        template_train_path_id: Uuid,
        reply_tx:
            oneshot::Sender<Result<todorailway_contracts::TemplateTrainPathView, EngineError>>,
    },

    LoadDraftTemplateTrainPath {
        draft_template_train_path_id: Uuid,
        reply_tx:
            oneshot::Sender<Result<todorailway_contracts::DraftTemplateTrainPathView, EngineError>>,
    },
    LoadExecutionMetaVec {
        search_start_unix_ms: SerializableUtc,
        search_end_unix_ms: SerializableUtc,
        reply_tx: oneshot::Sender<
            Result<
                Vec<(
                    todorailway_contracts::ScheduleExecutionView,
                    todorailway_contracts::ScheduleView,
                )>,
                EngineError,
            >,
        >,
    },
    LoadExecutionByExecutionId {
        execution_id: Uuid,
        reply_tx: oneshot::Sender<Result<ScheduleAndExecutionSet, EngineError>>,
    },
    LoadExecutionByScheduleId {
        schedule_id: Uuid,
        schedule_version: Option<u64>,
        reply_tx: oneshot::Sender<Result<todorailway_contracts::ScheduleAndExecution, EngineError>>,
    },

    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, EngineError>>,
    },
}
