use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;
use todorailway_core::CoreError;

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_engine_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum EngineError {
    // TODO: CoreErrorをそのままApiErrorに変換するのはあまり良くない気がする。CoreErrorの内容を見て、適切なApiErrorに変換するようにしたい。この実装はあくまでも仮のもの。
    #[error(transparent)]
    CoreError(#[from] CoreError),

    #[error("Dispatch actor not found. This means the session is already ended.")]
    DispatchActorNotFound,
}

impl From<EngineError> for ApiError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::CoreError(e) => core_to_api(e),
            EngineError::DispatchActorNotFound => ApiError::NotFound {
                message: "指定されたセッションが見つかりません。".to_string(),
                details: Some(
                    "Dispatch actor not found. This means the session is already ended."
                        .to_string(),
                ),
            },
        }
    }
}

pub fn core_to_api(error: CoreError) -> ApiError {
    match error {
        CoreError::ValidationError(e) => ApiError::InvalidInput {
            message: "不正な形式です。".to_string(),
            details: Some(e.to_string()),
        },

        CoreError::DispatcherError(e) => ApiError::InvalidState {
            message: "現在の状態では、指定された操作を実行できません。".to_string(),
            details: Some(e.to_string()),
        },

        CoreError::ScheduleError(e) => ApiError::NotFound {
            message: "指定されたスケジュールなどが見つかりません。".to_string(),
            details: Some(e.to_string()),
        },
        other => ApiError::Internal {
            message: "内部エラーが発生しました。".to_string(),
            details: Some(other.to_string()),
        },
    }
}
