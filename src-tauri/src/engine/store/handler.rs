use chrono::{DateTime, Utc};

use todorailway_io::{
    DispatchSessionInitData, IoError, IoSchedule, PersistenceRequest, TodorailwayStore,
};
use todorailway_types::ScheduleKey;
use tokio::sync::{mpsc, oneshot};

use crate::{engine::store::message::StoreRequest, error::TauriError};

#[derive(Clone)]
pub struct StoreHandler {
    tx: mpsc::Sender<StoreRequest>,
}

#[async_trait::async_trait]
impl TodorailwayStore for StoreHandler {
    async fn load_dispatch_session_init_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<DispatchSessionInitData, IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::LoadDispatchSessionInitLatest { now, res_tx };

        if self.tx.send(request).await.is_err() {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to send request to store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        }

        let Ok(result) = res_rx.await else {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to receive response from store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        };

        result
    }

    async fn apply_persistence_request(
        &self,
        persistence_request: PersistenceRequest,
    ) -> Result<(), IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::ApplyPersistenceRequest {
            persistence_request,
            res_tx,
        };

        if self.tx.send(request).await.is_err() {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to send request to store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        }

        let Ok(result) = res_rx.await else {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to receive response from store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        };

        result
    }

    async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::SaveInstanceSchedule { schedule, res_tx };

        if self.tx.send(request).await.is_err() {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to send request to store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        }

        let Ok(result) = res_rx.await else {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to receive response from store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        };

        result
    }

    async fn archive_instance_schedule(&self, schedule_key: ScheduleKey) -> Result<(), IoError> {
        let (res_tx, res_rx) = oneshot::channel();

        let request = StoreRequest::ArchiveInstanceSchedule {
            schedule_key,
            res_tx,
        };

        if self.tx.send(request).await.is_err() {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to send request to store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorにリクエストを送信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        }

        let Ok(result) = res_rx.await else {
            let e = TauriError::StoreActorNotFound {
                details: "Failed to receive response from store actor".into(),
            };
            tracing::error!(
                "StoreHandler: Actorから応答を受信できませんでした。Actorが内部でクラッシュしている可能性があります。"
            );
            return Err(IoError::Internal {
                details: format!("store actor died: {e}"),
            });
        };

        result
    }
}

impl StoreHandler {
    pub(crate) fn new(tx: mpsc::Sender<StoreRequest>) -> Self {
        Self { tx }
    }
}
