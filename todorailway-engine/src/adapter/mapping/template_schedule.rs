use todorailway_types::TemplateScheduleId;

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_into_json_string, try_naivetime_from_string,
        try_string_into_uuid, try_timedelta_millis_into_timedelta,
    },
};

use super::*;

pub(crate) fn try_template_schedule_io_into_mapping(
    io: io::IoTemplateSchedule,
) -> Result<core::TemplateScheduleRestoreMap, EngineError> {
    let id = TemplateScheduleId::from_uuid(try_string_into_uuid(io.id, "template_schedule.id")?);

    Ok(core::TemplateScheduleRestoreMap {
        id,
        name: io.name,
        note: io.note,
        train_paths: try_from_json_string(&io.train_paths_json)?,
        start_time: try_naivetime_from_string(&io.start_time, "template_schedule.start_time")?,
        cached_duration: try_timedelta_millis_into_timedelta(
            io.cached_duration_ms,
            "template_schedule.cached_duration",
        )?,
    })
}

pub(crate) fn try_template_schedule_mapping_into_io(
    mapping: &core::TemplateSchedulePersistMap,
) -> Result<io::IoTemplateSchedule, EngineError> {
    Ok(io::IoTemplateSchedule {
        id: mapping.id.as_uuid().to_string(),
        name: mapping.name.clone(),
        note: mapping.note.clone(),
        train_paths_json: try_into_json_string(&mapping.train_paths)?,
        start_time: mapping.start_time.to_string(),
        cached_duration_ms: mapping.cached_duration.num_milliseconds(),
    })
}
