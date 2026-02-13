use serde::Serialize;
use serde_json::Value;

use crate::error::{CoreError, ProcessError, RunningError, ValidationError};

/// エラーメッセージの中に「動的な値（例：あと5分待ってください）」を含めたい場合は、Rust側から params として数値を返し、フロント側で i18next の補完機能（Interpolation）を使う
#[derive(Debug, Serialize)]
#[serde(tag = "code", content = "params")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApiError {
    Other(String),
    Unknown,
}

impl From<CoreError> for ApiError {
    fn from(err: CoreError) -> Self {
        match err {
            CoreError::ValidationError(err) => ApiError::from(err),
            CoreError::ProcessError(err) => ApiError::from(err),
            CoreError::RunningError(err) => ApiError::from(err),
            CoreError::Other(err) => ApiError::Other(err),
            CoreError::Unknown => ApiError::Unknown,
        }
    }
}

impl From<impl ToApi> for ApiError {
    fn from(err: impl ToApi) -> Self {}
}

pub trait ToApi {
    fn to_api_parts(&self) -> (String, Value);
}
