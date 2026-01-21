use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum DatabaseError {
    // #[error("Database error: {0}")]
    // Database(#[from] ),
    #[error("Unknown error")]
    Unknown,
}
