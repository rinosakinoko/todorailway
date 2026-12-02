use todorailway_io::{
    DeleteOpType, ExecutionEvent, IoDraftSchedule, IoDraftScheduleList,
    IoDraftTemplateScheduleForRestore, IoDraftTemplateScheduleList, IoDraftTemplateTrainPath,
    IoDraftTemplateTrainPathList, IoError, IoSchedule, IoScheduleList,
    IoTemplateScheduleForRestore, IoTemplateScheduleList, IoTemplateTrainPath,
    IoTemplateTrainPathList, SaveOpType, ScheduleAndExecutionData,
    ScheduleExecutionPersistMetaData, ScheduleExecutionRestoreMetaData, UpsertOpType,
};
use tokio::sync::oneshot;

type StoreResTx<T> = oneshot::Sender<Result<T, IoError>>;
pub enum StoreRequest {
    ApplyDispatchPersistenceRequest {
        meta: ScheduleExecutionPersistMetaData,
        events: Vec<ExecutionEvent>,
        res_tx: StoreResTx<()>,
    },
    Save {
        op_type: SaveOpType,
        res_tx: StoreResTx<()>,
    },
    Upsert {
        op_type: UpsertOpType,
        res_tx: StoreResTx<()>,
    },
    Delete {
        op_type: DeleteOpType,
        res_tx: StoreResTx<()>,
    },
    ArchiveSchedule {
        schedule_id: String,
        schedule_version: Option<u64>,
        res_tx: StoreResTx<()>,
    },
    FindDraftIdByScheduleId {
        schedule_id: String,
        res_tx: StoreResTx<Option<String>>,
    },
    FindDraftIdByTemplateTrainPathId {
        template_train_path_id: String,
        res_tx: StoreResTx<Option<String>>,
    },
    LoadDispatchSessionInit {
        schedule_id: String,
        res_tx: StoreResTx<ScheduleAndExecutionData>,
    },
    LoadSchedule {
        schedule_id: String,
        res_tx: StoreResTx<IoSchedule>,
    },
    LoadScheduleForce {
        schedule_id: String,
        version: Option<u64>,
        res_tx: StoreResTx<IoSchedule>,
    },
    LoadTemplateSchedule {
        template_schedule_id: String,
        res_tx: StoreResTx<IoTemplateScheduleForRestore>,
    },
    LoadTemplateTrainPath {
        template_train_path_id: String,
        res_tx: StoreResTx<IoTemplateTrainPath>,
    },
    LoadDraftSchedule {
        draft_schedule_id: String,
        res_tx: StoreResTx<IoDraftSchedule>,
    },
    LoadDraftTemplateSchedule {
        draft_template_schedule_id: String,
        res_tx: StoreResTx<IoDraftTemplateScheduleForRestore>,
    },
    LoadDraftTemplateTrainPath {
        draft_template_train_path_id: String,
        res_tx: StoreResTx<IoDraftTemplateTrainPath>,
    },
    LoadScheduleList {
        res_tx: StoreResTx<IoScheduleList>,
    },
    LoadTemplateScheduleList {
        res_tx: StoreResTx<IoTemplateScheduleList>,
    },
    LoadTemplateTrainPathList {
        res_tx: StoreResTx<IoTemplateTrainPathList>,
    },
    LoadDraftScheduleList {
        res_tx: StoreResTx<IoDraftScheduleList>,
    },
    LoadDraftTemplateScheduleList {
        res_tx: StoreResTx<IoDraftTemplateScheduleList>,
    },
    LoadDraftTemplateTrainPathList {
        res_tx: StoreResTx<IoDraftTemplateTrainPathList>,
    },
    LoadExecutionMetaVec {
        search_start_time: i64,
        search_end_time: i64,
        res_tx: StoreResTx<Vec<(ScheduleExecutionRestoreMetaData, IoSchedule)>>,
    },
    LoadScheduleExecutionByExecutionId {
        execution_id: String,
        res_tx: StoreResTx<(
            ScheduleExecutionRestoreMetaData,
            Vec<ExecutionEvent>,
            IoSchedule,
        )>,
    },
    LoadScheduleExecutionByScheduleId {
        schedule_id: String,
        schedule_version: Option<u64>,
        res_tx: StoreResTx<ScheduleAndExecutionData>,
    },
}
