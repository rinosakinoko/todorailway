use chrono::Utc;
use todorailway_io::{IoError, IoErrorKind, IoOp};

pub(super) fn now_timestamp_millis() -> i64 {
    Utc::now().timestamp_millis()
}

pub(super) fn internal_io_error(
    e: impl std::error::Error + Send + Sync + 'static,
    op: IoOp,
) -> IoError {
    IoError {
        op,
        kind: IoErrorKind::Internal {
            source: Some(Box::new(e)),
            details: None,
        },
    }
}
