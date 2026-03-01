use serde::Serialize;
use thiserror::Error;
use todorailway_app::error::AppError;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "api_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApiError {
    #[error(transparent)]
    AppError(#[from] AppError),

    #[error("Failed to lock TodorailwayApp")]
    TodorailwayAppLockPoisoned,
}
