use chrono::{DateTime, Utc};
use todorailway_core::dispatch_session::CoreDispatchSessionResponse;
use todorailway_engine::{DispatchSession, EngineError};
use todorailway_types::TaskId;
use tokio::sync::{mpsc, oneshot};

use crate::{
    engine::session::dispatch::message::{DispatchRequest, RequestType},
    error::TauriError,
};

pub(crate) struct DispatchHandler {
    tx: mpsc::Sender<DispatchRequest>,
}

#[async_trait::async_trait]
impl DispatchSession for DispatchHandler {
    /// ## Errors
    /// - `EngineError::DispatchActorNotFound`: Actorにリクエストを送信できない、またはActorから応答を受信できない場合に発生します。これは、Actorが内部でクラッシュしている可能性があることを意味します。
    async fn start(&self, now: DateTime<Utc>) -> Result<CoreDispatchSessionResponse, EngineError> {
        let request_type = RequestType::Start { now };
        self.request(request_type).await
    }

    /// ## Errors
    /// - `EngineError::DispatchActorNotFound`: Actorにリクエストを送信できない、またはActorから応答を受信できない場合に発生します。これは、Actorが内部でクラッシュしている可能性があることを意味します。
    async fn next(&self, now: DateTime<Utc>) -> Result<CoreDispatchSessionResponse, EngineError> {
        let request_type = RequestType::Next { now };
        self.request(request_type).await
    }

    /// ## Errors
    /// - `EngineError::DispatchActorNotFound`: Actorにリクエストを送信できない、またはActorから応答を受信できない場合に発生します。これは、Actorが内部でクラッシュしている可能性があることを意味します。
    async fn complete_task(
        &self,
        task_id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<CoreDispatchSessionResponse, EngineError> {
        let request_type = RequestType::CompleteTask { task_id, now };
        self.request(request_type).await
    }

    async fn temporarily_close(&self, now: DateTime<Utc>) -> Result<(), EngineError> {
        unimplemented!()
    }

    async fn terminate(&self, now: DateTime<Utc>) -> Result<(), EngineError> {
        unimplemented!()
    }
}

impl DispatchHandler {
    pub(crate) fn new(tx: mpsc::Sender<DispatchRequest>) -> Self {
        Self { tx }
    }
    /// ## Errors
    /// - `EngineError::DispatchActorNotFound`: Actorにリクエストを送信できない、またはActorから応答を受信できない場合に発生します。これは、Actorが内部でクラッシュしている可能性があることを意味します。
    async fn request(
        &self,
        request_type: RequestType,
    ) -> Result<CoreDispatchSessionResponse, EngineError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = DispatchRequest {
            request_type,
            res_tx,
        };

        // 送信に失敗する = 受信側がドロップされている = Actorが死んでいる。
        if self.tx.send(request).await.is_err() {
            let e = TauriError::DispatchActorNotFound {
                details: "Failed to send request to dispatch actor".into(),
            };
            tracing::error!(
                "DispatchHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(EngineError::Internal {
                details: format!("dispatch actor died:{e}"),
            });
        }

        // 受信できない = 送信側がドロップされている = Actorが死んでいる。なので、受信できない場合もDispatchActorNotFoundエラーを返す。

        if let Ok(responce) = res_rx.await {
            responce.map_err(Into::into)
        } else {
            let e = TauriError::DispatchActorNotFound {
                details: "Failed to receive response from dispatch actor".into(),
            };
            tracing::error!(
                "DispatchHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            Err(EngineError::Internal {
                details: format!("dispatch actor died:{e}"),
            })
        }
    }
}
