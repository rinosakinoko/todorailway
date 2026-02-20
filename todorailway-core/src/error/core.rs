use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

use crate::error::{DispatcherError, ProcessError, RunningError, ScheduleError, ValidationError};

#[derive(Debug, Serialize, TS, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/error.ts")]
pub enum CoreError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    ProcessError(#[from] ProcessError),

    #[error(transparent)]
    DispatcherError(#[from] DispatcherError),

    #[error(transparent)]
    RunningError(#[from] RunningError),

    #[error(transparent)]
    ScheduleError(#[from] ScheduleError),

    #[error("OtherError: {0}")]
    Other(String),

    #[error("UnknownError")]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_bindings() {
        let conf = ts_rs::Config::new();
        // 各構造体の export_all() を呼ぶことで、
        // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
        CoreError::export_all(&conf).expect("TS bindings export failed");
    }
}
