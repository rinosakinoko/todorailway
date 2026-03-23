use std::sync::Arc;

use todorailway_app::{
    logic::action_handler::{classfy_action, ActionClass},
    TodorailwayApp,
};
use todorailway_contracts::{ActionExecutionStatus, ActionForm, ApiError, OperationInfo};
use todorailway_io::TodorailwayStore;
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
    Saved,
    Loaded,
    HttpOk,
    // 必要ならレスポンス内容を入れる
}

pub enum ActorStatus {
    Normal,
    Busy { current_job: Uuid },
}
/// todorailway_appに処理を依頼する役割を持つアクター
pub struct AppActor {
    app: TodorailwayApp,
    rx: mpsc::Receiver<AppMsg>,
    tx: mpsc::Sender<AppMsg>, // 自分宛送信用（ジョブが完了したらここへ送る）。Self::run内で感知する
    status: ActorStatus,
}

impl AppActor {
    pub fn new(app: TodorailwayApp, rx: mpsc::Receiver<AppMsg>, tx: mpsc::Sender<AppMsg>) -> Self {
        Self {
            app,
            rx,
            tx,
            status: ActorStatus::Normal,
        }
    }

    pub async fn run(mut self) {
        // こちらが何らかの処理をしているときに、tx.send()された場合は、tx側はスリープさせて待機してもらう。whileループが回ってきて、rx.recv()で受信するまで待っててねってこと。これによってコマンドの直列化を行っているのだ。
        while let Some(msg) = self.rx.recv().await {
            match msg {
                AppMsg::GetOperationInfo { reply_tx } => {
                    if self.is_busy() {
                        reply_busy_error(reply_tx);
                        continue;
                    }
                    let result = self.app.get_current_operation_info();
                    let _ = reply_tx.send(result);
                }
                AppMsg::Action { form, reply_tx } => {
                    if self.is_busy() {
                        reply_busy_error(reply_tx);
                        continue;
                    }
                    match classfy_action(&form) {
                        ActionClass::NeedsIo => {
                            let job_id = Uuid::new_v4();
                            self.status = ActorStatus::Busy {
                                current_job: job_id,
                            };
                            let _ = reply_tx.send(Ok(ActionExecutionStatus::Pending { job_id }));
                        }
                        ActionClass::Fast => {
                            let result = self
                                .app
                                .action(form.into_command())
                                .await
                                .map(|r| r.into_ready());
                            let _ = reply_tx.send(result);
                        }
                    }
                }
                AppMsg::IoJobFinished { job_id, result } => {
                    // ジョブ完了時の処理
                    self.status = ActorStatus::Normal;
                }
            }
        }
    }

    async fn process_io_job<F, T>(
        &mut self,
        io_task: F,
        reply: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    ) -> ()
    where
        F: FnOnce(Arc<dyn TodorailwayStore>) -> Result<T, ApiError>,
    {
        let store = self.app.store();
        tokio::spawn(async { io_task(store) });
    }

    fn is_busy(&self) -> bool {
        matches!(self.status, ActorStatus::Busy { .. })
    }
}

fn reply_busy_error<T>(reply: oneshot::Sender<Result<T, ApiError>>) {
    let _ = reply.send(Err(ApiError::Busy {
        message: "現在、別の操作を処理中です。しばらくしてから再度お試しください。".to_string(),
        details: None,
    }));
}
