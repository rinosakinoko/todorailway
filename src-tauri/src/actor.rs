use todorailway_app::TodorailwayApp;
use todorailway_contracts::{ActionForm, ApiError, OperationInfo};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

/// リモコン
#[derive(Clone)]
pub struct AppActorHandle {
    pub tx: mpsc::Sender<AppMsg>,
}

pub enum AppMsg {
    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, ApiError>>,
    },
    Action {
        form: ActionForm,
        reply_tx: oneshot::Sender<Result<OperationInfo, ApiError>>,
    },

    // ---- ジョブ完了通知（外部タスク→Actorへ戻す） ----
    IoJobFinished {
        job_id: Uuid,
        result: Result<IoJobResult, ApiError>,
    },
}

#[derive(Debug, Clone)]
pub enum IoJobResult {
    Saved,
    Loaded,
    HttpOk,
    // 必要ならレスポンス内容を入れる
}

/// todorailway_appに処理を依頼する役割を持つアクター
pub struct AppActor {
    app: TodorailwayApp,
    rx: mpsc::Receiver<AppMsg>,
    tx: mpsc::Sender<AppMsg>, // 自分宛送信用（ジョブが完了したらここへ送る）。Self::run内で感知する
}

impl AppActor {
    pub fn new(app: TodorailwayApp, rx: mpsc::Receiver<AppMsg>, tx: mpsc::Sender<AppMsg>) -> Self {
        Self { app, rx, tx }
    }

    pub async fn run(mut self) {
        // こちらが何らかの処理をしているときに、tx.send()された場合は、tx側はスリープさせて待機してもらう。whileループが回ってきて、rx.recv()で受信するまで待っててねってこと。これによってコマンドの直列化を行っているのだ。
        while let Some(msg) = self.rx.recv().await {
            match msg {
                AppMsg::GetOperationInfo { reply_tx } => {
                    let result = self.app.get_current_operation_info();
                    let _ = reply_tx.send(result);
                }
                AppMsg::Action { form, reply_tx } => {
                    let result = self.app.action(form.into_command()).await;
                    let _ = reply_tx.send(result);
                }
                AppMsg::IoJobFinished { job_id, result } => {
                    // ジョブ完了時の処理
                }
            }
        }
    }
}
