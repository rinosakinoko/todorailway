use chrono::{DateTime, Utc};
use todorailway_core::dispatch_session::dto::PersistenceRequest;
use todorailway_io::DispatchSessionInitData;
use tokio::sync::{mpsc, oneshot};

use crate::{EngineError, engine_old::store::message::StoreRequest};

pub struct StoreHandler {
    tx: mpsc::Sender<StoreRequest>,
}

impl StoreHandler {
    pub(crate) fn new(tx: mpsc::Sender<StoreRequest>) -> Self {
        Self { tx }
    }

    pub(crate) async fn load_dispatch_session_init_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<DispatchSessionInitData, EngineError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::LoadDispatchSessionInitLatest { now, res_tx };

        if self.tx.send(request).await.is_err() {
            tracing::error!(
                "StoreHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(EngineError::StoreActorNotFound);
        }

        let Ok(result) = res_rx.await else {
            tracing::error!(
                "StoreHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(EngineError::StoreActorNotFound);
        };

        result.map_err(Into::into)
    }

    pub(crate) async fn apply_persistence_request(
        &self,
        persistence_request: PersistenceRequest,
    ) -> Result<(), EngineError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::ApplyPersistenceRequest {
            persistence_request,
            res_tx,
        };

        if self.tx.send(request).await.is_err() {
            tracing::error!(
                "StoreHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(EngineError::StoreActorNotFound);
        }

        let Ok(result) = res_rx.await else {
            tracing::error!(
                "StoreHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(EngineError::StoreActorNotFound);
        };

        result.map_err(Into::into)
    }
}
