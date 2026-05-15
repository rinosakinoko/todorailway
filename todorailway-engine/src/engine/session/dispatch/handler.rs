use chrono::{DateTime, Utc};
use todorailway_types::TaskId;
use tokio::sync::{mpsc, oneshot};

use crate::{
    engine::session::dispatch::message::{DispatchRequest, DispatchResponse, RequestType},
    error::EngineError,
};

pub(crate) struct DispatchHandler {
    tx: mpsc::Sender<DispatchRequest>,
}
impl DispatchHandler {
    pub(crate) fn new(tx: mpsc::Sender<DispatchRequest>) -> Self {
        Self { tx }
    }

    pub(crate) async fn start(&self, now: DateTime<Utc>) -> Result<DispatchResponse, EngineError> {
        let request_type = RequestType::Start { now };
        self.request(request_type).await
    }

    pub(crate) async fn next(&self, now: DateTime<Utc>) -> Result<DispatchResponse, EngineError> {
        let request_type = RequestType::Next { now };
        self.request(request_type).await
    }

    pub(crate) async fn complete_task(
        &self,
        now: DateTime<Utc>,
        task_id: TaskId,
    ) -> Result<DispatchResponse, EngineError> {
        let request_type = RequestType::CompleteTask { task_id, now };
        self.request(request_type).await
    }

    async fn request(&self, request_type: RequestType) -> Result<DispatchResponse, EngineError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = DispatchRequest {
            request_type,
            res_tx,
        };

        // 送信に失敗する = 受信側がドロップされている = Actorが死んでいる。
        if self.tx.send(request).await.is_err() {
            tracing::error!(
                "DispatchHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(EngineError::DispatchActorNotFound);
        }

        // 受信できない = 送信側がドロップされている = Actorが死んでいる。なので、受信できない場合もDispatchActorNotFoundエラーを返す。

        if let Ok(responce) = res_rx.await {
            Ok(responce)
        } else {
            tracing::error!(
                "DispatchHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            Err(EngineError::DispatchActorNotFound)
        }
    }
}
