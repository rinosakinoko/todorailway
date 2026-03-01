use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/api_error.ts")]
pub enum ApiError {
    #[error("Invalid state: {message}")]
    InvalidState { message: String },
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
