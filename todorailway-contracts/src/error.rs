use std::{error::Error, fmt::Display};

use serde::{Deserialize, Serialize};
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
    InvalidInput {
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
    Busy {
        message: String,
        details: Option<String>,
    },

    #[serde(rename_all = "camelCase")]
    Client {
        message: String,
        details: Option<String>,
    },
}

impl ApiError {
    pub fn tdr_api_error_type(&self) -> &str {
        match self {
            ApiError::NotInitialized { .. } => "NOT_INITIALIZED",
            ApiError::InvalidInput { .. } => "INVALID_INPUT",
            ApiError::InvalidState { .. } => "INVALID_STATE",
            ApiError::NotFound { .. } => "NOT_FOUND",
            ApiError::Internal { .. } => "INTERNAL",
            ApiError::Io { .. } => "IO",
            ApiError::Busy { .. } => "BUSY",
            ApiError::Client { .. } => "CLIENT",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            ApiError::NotInitialized { message, .. }
            | ApiError::InvalidInput { message, .. }
            | ApiError::InvalidState { message, .. }
            | ApiError::NotFound { message, .. }
            | ApiError::Internal { message, .. }
            | ApiError::Io { message, .. }
            | ApiError::Busy { message, .. }
            | ApiError::Client { message, .. } => message,
        }
    }
    pub fn details(&self) -> Option<&str> {
        match self {
            ApiError::NotInitialized { details, .. }
            | ApiError::InvalidInput { details, .. }
            | ApiError::InvalidState { details, .. }
            | ApiError::NotFound { details, .. }
            | ApiError::Internal { details, .. }
            | ApiError::Io { details, .. }
            | ApiError::Busy { details, .. }
            | ApiError::Client { details, .. } => details.as_deref(),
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

pub fn to_api_err_not_initialized(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::NotInitialized {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_invalid_input(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::InvalidInput {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_invalid_state(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::InvalidState {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_not_found(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::NotFound {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_internal(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::Internal {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_io(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::Io {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_busy(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::Busy {
        message: message.into(),
        details: Some(err.to_string()),
    }
}

pub fn to_api_err_client(err: impl Error, message: impl Into<String>) -> ApiError {
    ApiError::Client {
        message: message.into(),
        details: Some(err.to_string()),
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
