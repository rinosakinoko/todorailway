use todorailway_app::TodorailwayApp;
use todorailway_contracts::{ActionForm, ApiError, OperationInfo};
use tokio::sync::{mpsc, oneshot};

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
}

/// todorailway_appに処理を依頼する役割を持つアクター
pub struct AppActor {
    app: TodorailwayApp,
    rx: mpsc::Receiver<AppMsg>,
}

impl AppActor {
    pub fn new(app: TodorailwayApp, rx: mpsc::Receiver<AppMsg>) -> Self {
        Self { app, rx }
    }

    pub async fn run(mut self) {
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
            }
        }
    }
}
