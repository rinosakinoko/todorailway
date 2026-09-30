use serde::{Deserialize, Serialize};
use std::fmt::Display;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(tag = "tdr_api_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
pub enum ApiError {
    // あまり粒度を細かくしすぎないこと。細かすぎるとフロントエンドが死ぬ。
    #[serde(rename_all = "camelCase")]
    SetupFailed {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Io {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    InvalidSequence {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Validation {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Internal {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    ApiConnection {
        message: String,
        details: Option<String>,
    },
}

impl ApiError {
    pub fn tdr_api_error_type(&self) -> &str {
        match self {
            ApiError::SetupFailed { .. } => "SETUP_FAILED",
            ApiError::Io { .. } => "IO",
            ApiError::InvalidSequence { .. } => "INVALID_SEQUENCE",
            ApiError::Validation { .. } => "VALIDATION",
            ApiError::Internal { .. } => "INTERNAL",
            ApiError::ApiConnection { .. } => "API_CONNECTION",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            ApiError::SetupFailed { message, .. }
            | ApiError::Io { message, .. }
            | ApiError::InvalidSequence { message, .. }
            | ApiError::Validation { message, .. }
            | ApiError::Internal { message, .. }
            | ApiError::ApiConnection { message, .. } => message.as_str(),
        }
    }
    pub fn details(&self) -> Option<&str> {
        match self {
            ApiError::SetupFailed { details, .. }
            | ApiError::Io { details, .. }
            | ApiError::InvalidSequence { details, .. }
            | ApiError::Validation { details, .. }
            | ApiError::Internal { details, .. }
            | ApiError::ApiConnection { details, .. } => details.as_deref(),
        }
    }
}

impl Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {} (詳細: {})",
            self.tdr_api_error_type(),
            self.message(),
            self.details().unwrap_or("詳細情報なし")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_bindings() {
        let conf = ts_rs::Config::new();
        // 各構造体の export_all() を呼ぶことで、
        // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
        ApiError::export_all(&conf).expect("TS bindings export failed");
    }
}
