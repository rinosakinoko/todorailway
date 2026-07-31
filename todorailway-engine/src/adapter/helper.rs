use std::str::FromStr;

use chrono::{DateTime, Utc};

use todorailway_types::ScheduleKey;
use uuid::Uuid;

use crate::{
    EngineError, EngineErrorKind, EngineOp,
    error::{InvariantViolatedError, OtherError},
};

pub(crate) fn try_string_into_uuid(
    s: String,
    field_name_for_error: &str,
) -> Result<Uuid, EngineError> {
    Uuid::from_str(&s).map_err(|e| {
        InvariantViolatedError {
            details: format!("Invalid UUID format in {}", field_name_for_error),
            source: Some(Box::new(e)),
        }
        .into_engine_error(EngineOp::DataParsing)
    })
}

pub(crate) fn try_timestamp_millis_into_datetime(
    millis: i64,
    field_name_for_error: &str,
) -> Result<DateTime<Utc>, EngineError> {
    DateTime::from_timestamp_millis(millis).ok_or_else(|| {
        InvariantViolatedError {
            details: format!(
                "Invalid timestamp format in {}: timestamp `{}` is invalid. ",
                field_name_for_error, millis
            ),
            source: None,
        }
        .into_engine_error(EngineOp::DataParsing)
    })
}
pub(crate) fn try_timedelta_millis_into_timedelta(
    millis: i64,
    field_name_for_error: &str,
) -> Result<chrono::TimeDelta, EngineError> {
    chrono::TimeDelta::try_milliseconds(millis).ok_or_else(|| {
        InvariantViolatedError {
            details: format!(
                "Invalid timedelta format in {}: duration `{}` is invalid. ",
                field_name_for_error, millis
            ),
            source: None,
        }
        .into_engine_error(EngineOp::DataParsing)
    })
}
pub(crate) fn try_naivetime_from_string(
    s: &str,
    field_name_for_error: &str,
) -> Result<chrono::NaiveTime, EngineError> {
    chrono::NaiveTime::parse_from_str(s, "%H:%M:%S").map_err(|e| EngineError {
        op: EngineOp::DataParsing,
        kind: EngineErrorKind::CorruptedData,
        source: Box::new(e),
    })
}

pub(crate) fn naivetime_into_string(time: chrono::NaiveTime, field_name_for_error: &str) -> String {
    time.format("%H:%M:%S").to_string()
}

pub(crate) fn naivedate_into_string(date: chrono::NaiveDate, field_name_for_error: &str) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub(crate) fn try_naivedate_from_string(
    s: &str,
    field_name_for_error: &str,
) -> Result<chrono::NaiveDate, EngineError> {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|e| EngineError {
        op: EngineOp::DataParsing,
        kind: EngineErrorKind::CorruptedData,
        source: Box::new(e),
    })
}

pub(crate) fn try_from_json_string<T: serde::de::DeserializeOwned>(
    json: &str,
) -> Result<T, EngineError> {
    serde_json::from_str(json).map_err(|e| {
        InvariantViolatedError {
            details: format!("Failed to parse JSON: {}", e),
            source: Some(Box::new(e)),
        }
        .into_engine_error(EngineOp::DataParsing)
    })
}

pub(crate) fn try_into_json_string(value: &impl serde::Serialize) -> Result<String, EngineError> {
    serde_json::to_string(value).map_err(|e| {
        InvariantViolatedError {
            details: format!("Failed to serialize JSON: {}", e),
            source: Some(Box::new(e)),
        }
        .into_engine_error(EngineOp::DataParsing)
    })
}

pub(crate) fn schedule_key_to_parts(schedule_key: &ScheduleKey) -> (String, u64) {
    (
        schedule_key.uuid().to_string(),
        schedule_key.version_value(),
    )
}

pub(crate) fn try_train_type_from_str(
    s: &str,
) -> Result<todorailway_types::TrainType, EngineError> {
    todorailway_types::TrainType::from_str(s).map_err(|e| EngineError {
        op: EngineOp::DataParsing,
        kind: EngineErrorKind::CorruptedData,
        source: Box::new(OtherError {
            details: format!("Invalid train type in  {}", e),
        }),
    })
}
