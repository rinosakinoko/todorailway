use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::DispatcherError;

#[derive(Debug, Clone)]
pub(crate) enum DispatcherInternalStatus {
    BeforeDepature {
        prev_train_path_id: Option<Uuid>,
        next_train_path_id: Option<Uuid>, // 復元用に外部から注入されるだけ
    },
    Stopping {
        current_train_path_id: Uuid,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    },
    Running {
        current_train_path_id: Uuid,
        current_timeline_element_id: Uuid,
        current_element_start: DateTime<Utc>,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    },
    Finished,
}

impl DispatcherInternalStatus {
    // ----------------------
    // matchヘルパー
    // ----------------------

    /// StoppingまたはRunning状態であることを確認した後、train_path_idのコピーを返す。
    /// &self -> Result<(train_path_id, timeline_element_id, element_start), DispatcherError>
    /// ## Errors
    /// - BeforeDepature状態であれば、`DispatcherError::NoTrainPathSet`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone`エラーを返す。
    pub(crate) fn require_after_depature(&self) -> Result<Uuid, DispatcherError> {
        match self {
            Self::BeforeDepature { .. } => Err(DispatcherError::NoTrainPathSet),
            Self::Stopping {
                current_train_path_id,
                ..
            } => Ok(*current_train_path_id),
            Self::Running {
                current_train_path_id,
                ..
            } => Ok(*current_train_path_id),
            Self::Finished { .. } => Err(DispatcherError::AllTheTrainPathIsGone),
        }
    }

    pub(crate) fn prev_train_path_id(&self) -> Option<Uuid> {
        match self {
            Self::BeforeDepature {
                prev_train_path_id, ..
            } => *prev_train_path_id,
            Self::Stopping {
                prev_train_path_id, ..
            } => *prev_train_path_id,
            Self::Running {
                prev_train_path_id, ..
            } => *prev_train_path_id,
            Self::Finished { .. } => None,
        }
    }
    pub(crate) fn prev_timeline_element_id(&self) -> Option<Uuid> {
        match self {
            Self::BeforeDepature { .. } => None,
            Self::Stopping {
                prev_timeline_element_id,
                ..
            } => *prev_timeline_element_id,
            Self::Running {
                prev_timeline_element_id,
                ..
            } => *prev_timeline_element_id,
            Self::Finished { .. } => None,
        }
    }
}
