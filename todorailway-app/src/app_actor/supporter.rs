use todorailway_contracts::{
    ActionExecutionStatus, ActionForm, ApiError, DispatcherInfo, OperationInfo,
    PendingTaskCompletionStatus, TaskInfo,
};

use todorailway_core::models::raw::RawSchedule;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

/// リモコン
#[derive(Clone)]
pub struct AppActorHandle {
    tx: mpsc::Sender<AppMsg>,
}

impl AppActorHandle {
    pub fn new(tx: mpsc::Sender<AppMsg>) -> Self {
        Self { tx }
    }
    pub async fn send(&self, msg: AppMsg) -> Result<(), ApiError> {
        self.tx.send(msg).await.map_err(|_| ApiError::Internal {
            message: "Actorへ送信できませんでした。Actorが停止している可能性があります。"
                .to_string(),
            details: None,
        })
    }
}

pub enum AppMsg {
    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, ApiError>>,
    },
    GetPendingTasksInfo {
        reply_tx: oneshot::Sender<Result<Vec<TaskInfo>, ApiError>>,
    },
    Action {
        form: ActionForm,
        reply_tx: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    },

    // 完了jobのポーリング用
    CheckJobCompletion {
        job_id: Uuid,
        reply_tx: oneshot::Sender<Result<PendingTaskCompletionStatus, ApiError>>,
    },

    // ---- ジョブ完了通知（外部タスク→Actorへ戻す） ----
    IoJobFinished {
        job_id: Uuid,
        io_result: Result<IoJobResult, ApiError>,
    },
}

#[derive(Debug, Clone)]
pub enum IoJobResult {
    InitialScheduleLoaded {
        schedule: RawSchedule,
    },
    ScheduleWithRecoveryInfoLoaded {
        schedule: RawSchedule,
        dispatcher_info: Box<DispatcherInfo>,
    },
    ReplanFetched {
        replan_json: String,
    },
    Saved,
    // 必要ならレスポンス内容を入れる
}

#[derive(Debug, Clone)]
pub enum ActorStatus {
    Normal,
    Busy { current_job: Uuid },
}
