use std::str::FromStr;

use chrono::{DateTime, Utc};
use todorailway_io::IoError;
use uuid::Uuid;

pub(crate) fn try_string_into_uuid(field_name: &str, s: String) -> Result<Uuid, IoError> {
    Uuid::from_str(&s).map_err(|e| IoError::BrokenDataDetected {
        details: format!("Invalid UUID format in {}", field_name),
        source: Some(Box::new(e)),
    })
}

pub(crate) fn try_timestamp_millis_into_datetime(
    field_name: &str,
    millis: i64,
) -> Result<DateTime<Utc>, IoError> {
    DateTime::from_timestamp_millis(millis).ok_or_else(|| IoError::BrokenDataDetected {
        details: format!(
            "Invalid timestamp format in {}: timestamp `{}` is invalid. ",
            field_name, millis
        ),
        source: None,
    })
}
