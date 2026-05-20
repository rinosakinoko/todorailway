use todorailway_contracts::{ApiError, DispatchCommand, OperationCommand, OperationInfo};

use tokio::sync::{mpsc, oneshot};

use crate::{engine::message::EngineRequest, error::TauriError};

pub(crate) struct EngineHandler {
    tx: mpsc::Sender<EngineRequest>,
}
impl EngineHandler {
    pub(crate) fn new(tx: mpsc::Sender<EngineRequest>) -> Self {
        Self { tx }
    }

    pub(crate) async fn apply_dispatch_command(
        &self,
        command: DispatchCommand,
    ) -> Result<OperationInfo, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyDispatchCommand { command, reply_tx };

        if let Err(e) = self.tx.send(request).await {
            let e = TauriError::EngineActorNotFound {
                details: e.to_string(),
            };
            tracing::error!(
                "EngineHandler: EngineActorとの通信チャネルへの送信に失敗しました。詳細: {:?}",
                e
            );
            return Err(ApiError::Internal {
                message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                details: Some(e.to_string()),
            });
        }
        match reply_rx.await {
            Ok(result) => result.map_err(Into::into),
            Err(e) => {
                let e = TauriError::EngineActorNotFound {
                    details: e.to_string(),
                };
                tracing::error!(
                    "EngineHandler: EngineActorからの返信チャネルの受信に失敗しました。詳細: {:?}",
                    e
                );
                Err(ApiError::Internal {
                    message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                    details: Some(e.to_string()),
                })
            }
        }
    }

    pub(crate) async fn apply_operation_command(
        &self,
        command: OperationCommand,
    ) -> Result<OperationInfo, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let request = EngineRequest::ApplyOperationCommand { command, reply_tx };
        if let Err(e) = self.tx.send(request).await {
            let e = TauriError::EngineActorNotFound {
                details: e.to_string(),
            };
            tracing::error!(
                "EngineHandler: EngineActorとの通信チャネルへの送信に失敗しました。詳細: {:?}",
                e
            );
            return Err(ApiError::Internal {
                message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                details: Some(e.to_string()),
            });
        }
        match reply_rx.await {
            Ok(result) => result.map_err(Into::into),
            Err(e) => {
                let e = TauriError::EngineActorNotFound {
                    details: e.to_string(),
                };
                tracing::error!(
                    "EngineHandler: EngineActorからの返信チャネルの受信に失敗しました。詳細: {:?}",
                    e
                );
                Err(ApiError::Internal {
                    message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                    details: Some(e.to_string()),
                })
            }
        }
    }
}
