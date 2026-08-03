use todorailway_io::{
    DeleteOpType, DispatchPersistenceRequest, DispatchSessionInitData, IoDraftSchedule,
    IoDraftTemplateScheduleForRestore, IoDraftTemplateTrainPath, IoError, IoSchedule, IoTemplateScheduleForRestore,
    IoTemplateTrainPath, SaveOpType, UpsertOpType,
};
use tokio::sync::oneshot;

type StoreResTx<T> = oneshot::Sender<Result<T, IoError>>;
pub enum StoreRequest {
    ApplyDispatchPersistenceRequest {
        persistence_request: DispatchPersistenceRequest,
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
    ScheduleIsEditing {
        schedule_id: String,
        res_tx: StoreResTx<bool>,
    },
    LoadNextAvailableDispatchSessionInit {
        res_tx: StoreResTx<DispatchSessionInitData>,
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
        schedule_id: String,
        res_tx: StoreResTx<IoTemplateScheduleForRestore>,
    },
    LoadTemplateTrainPath {
        train_id: String,
        res_tx: StoreResTx<IoTemplateTrainPath>,
    },
    LoadDraftSchedule {
        schedule_id: String,
        res_tx: StoreResTx<IoDraftSchedule>,
    },
    LoadDraftTemplateSchedule {
        schedule_id: String,
        res_tx: StoreResTx<IoDraftTemplateScheduleForRestore>,
    },
    LoadDraftTemplateTrainPath {
        train_id: String,
        res_tx: StoreResTx<IoDraftTemplateTrainPath>,
    },
}
