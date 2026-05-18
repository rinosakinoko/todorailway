use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "todorailway_io_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IoError {}
