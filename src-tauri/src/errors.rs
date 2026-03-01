use serde::Serialize;
use thiserror::Error;
use todorailway_app::error::AppError;
use ts_rs::TS;

#[derive(Debug, Serialize, TS, Error)]
#[serde(tag = "api_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/error.ts")]
pub enum ApiError {
    #[error(transparent)]
    AppError(#[from] AppError),

    #[error("Failed to lock TodorailwayApp")]
    TodorailwayAppLockPoisoned,
}
