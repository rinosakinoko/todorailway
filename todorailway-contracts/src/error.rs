use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "tdr_api_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
pub enum ApiError {
    // あまり粒度を細かくしすぎないこと。細かすぎるとフロントエンドが死ぬ。
    NotInitialized {
        message: String,
        details: Option<String>,
    },

    InvalidInput {
        message: String,
        details: Option<String>,
    },

    InvalidState {
        message: String,
        details: Option<String>,
    },

    NotFound {
        message: String,
        details: Option<String>,
    },

    Internal {
        message: String,
        details: Option<String>,
    },

    Io {
        message: String,
        details: Option<String>,
    },

    Busy {
        message: String,
        details: Option<String>,
    },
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
