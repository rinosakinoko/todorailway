use todorailway_types::{DraftScheduleId, ScheduleId, ScheduleVersionId};

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_into_json_string, try_string_into_uuid,
        try_timestamp_millis_into_datetime,
    },
};

use super::*;

pub(crate) fn try_draft_schedule_io_into_mapping(
    io: io::IoDraftSchedule,
) -> Result<core::DraftScheduleMapping, EngineError> {
    let schedule_key = (
        ScheduleId::from_uuid(try_string_into_uuid(io.id_source, "draft_schedule.id")?),
        ScheduleVersionId::from_value(io.version),
    );
    let draft_id = DraftScheduleId::from_uuid(try_string_into_uuid(
        io.draft_id,
        "draft_schedule.draft_id",
    )?);

    Ok(core::DraftScheduleMapping {
        key_source: schedule_key,
        draft_id,
        name: io.name,
        note: io.note,
        is_archived: io.is_archived,
        start_time: try_timestamp_millis_into_datetime(io.start_time, "draft_schedule.start_time")?,
        tasks: try_from_json_string(&io.tasks_json)?,
        train_paths: try_from_json_string(&io.train_paths_json)?,
    })
}

pub(crate) fn try_draft_schedule_mapping_into_io(
    mapping: &core::DraftScheduleMapping,
) -> Result<io::IoDraftSchedule, EngineError> {
    let (schedule_id, schedule_version) = mapping.key_source;
    Ok(io::IoDraftSchedule {
        id_source: schedule_id.as_uuid().to_string(),
        version: schedule_version.value(),
        draft_id: mapping.draft_id.as_uuid().to_string(),
        name: mapping.name.clone(),
        note: mapping.note.clone(),
        is_archived: mapping.is_archived,
        start_time: mapping.start_time.timestamp_millis(),
        tasks_json: try_into_json_string(&mapping.tasks)?,
        train_paths_json: try_into_json_string(&mapping.train_paths)?,
    })
}
