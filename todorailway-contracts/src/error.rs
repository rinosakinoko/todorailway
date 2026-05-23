use serde::{Deserialize, Serialize};
use std::fmt::Display;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "tdr_api_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
pub enum ApiError {
    // あまり粒度を細かくしすぎないこと。細かすぎるとフロントエンドが死ぬ。
    #[serde(rename_all = "camelCase")]
    NotInitialized {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    UnsupportedInput {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    InvalidState {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    NotFound {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Internal {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Io {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    InvalidSession {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Validation {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Domain {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Busy {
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
            ApiError::NotInitialized { .. } => "NOT_INITIALIZED",
            ApiError::UnsupportedInput { .. } => "UNSUPPORTED_INPUT",
            ApiError::InvalidState { .. } => "INVALID_STATE",
            ApiError::NotFound { .. } => "NOT_FOUND",
            ApiError::Internal { .. } => "INTERNAL",
            ApiError::Io { .. } => "IO",
            ApiError::InvalidSession { .. } => "INVALID_SESSION",
            ApiError::Validation { .. } => "VALIDATION",
            ApiError::Domain { .. } => "DOMAIN",
            ApiError::Busy { .. } => "BUSY",
            ApiError::ApiConnection { .. } => "API_CONNECTION",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            ApiError::NotInitialized { message, .. }
            | ApiError::UnsupportedInput { message, .. }
            | ApiError::InvalidState { message, .. }
            | ApiError::NotFound { message, .. }
            | ApiError::Internal { message, .. }
            | ApiError::Io { message, .. }
            | ApiError::InvalidSession { message, .. }
            | ApiError::Validation { message, .. }
            | ApiError::Domain { message, .. }
            | ApiError::Busy { message, .. }
            | ApiError::ApiConnection { message, .. } => message,
        }
    }
    pub fn details(&self) -> Option<&str> {
        match self {
            ApiError::NotInitialized { details, .. }
            | ApiError::UnsupportedInput { details, .. }
            | ApiError::InvalidState { details, .. }
            | ApiError::NotFound { details, .. }
            | ApiError::Internal { details, .. }
            | ApiError::Io { details, .. }
            | ApiError::InvalidSession { details, .. }
            | ApiError::Validation { details, .. }
            | ApiError::Domain { details, .. }
            | ApiError::Busy { details, .. }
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
