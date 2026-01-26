use crate::{
    error::{ModelConstructError, ProcessError},
    models::{
        common::TimeRange,
        raw::{RawSchedule, RawTimelineElement},
        validated::{
            self, ValidatedBuffer, ValidatedSchedule, ValidatedSegment, ValidatedStaff,
            ValidatedTimelineElement,
        },
    },
};

/// prepare = parse + sort
pub fn prepare_raw_from_json(json: &str) -> Result<RawSchedule, ProcessError> {
    let raw: RawSchedule = serde_json::from_str(json)?;
    Ok(raw)
}

pub fn parse_schedule_from_raw(raw: RawSchedule) -> Result<ValidatedSchedule, ModelConstructError> {
    todo!("パース処理をここに実装")
}
