use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]

pub enum IoError {
    #[error("Broken data detected, details: {details}")]
    BrokenDataDetected { details: String },

    #[error(
        "Storage format is not supported. This error may occur when the data format is incompatible with the current implementation. Please update your app to the latest version and restart it. Details: {details}"
    )]
    UnsupportedStorageFormat { details: String },

    #[error("Failed to access storage, details: {details}")]
    StoreAccess { details: String },

    #[error("Internal error, details: {details}")]
    Internal { details: String },
}
