use todorailway_contracts::{ActionExecutionStatus, ActionForm, ApiError, OperationInfo};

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
    Action {
        form: ActionForm,
        reply_tx: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    },

    // ---- ジョブ完了通知（外部タスク→Actorへ戻す） ----
    IoJobFinished {
        job_id: Uuid,
        result: Result<IoJobResult, ApiError>,
    },
}

#[derive(Debug, Clone)]
pub enum IoJobResult {
    InitFromJsonLoaded { json_str: String },
    ReplanFetched { replan_json: String },
    Saved,
    // 必要ならレスポンス内容を入れる
}

pub type IoJobFinishedPayload = Result<IoJobResult, ApiError>;

pub enum ActorStatus {
    Normal,
    Busy { current_job: Uuid },
}
