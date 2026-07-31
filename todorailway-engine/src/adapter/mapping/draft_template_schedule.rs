use todorailway_types::{DraftTemplateScheduleId, TemplateScheduleId};

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_into_json_string, try_naivetime_from_string, try_string_into_uuid,
    },
};

use super::*;

pub(crate) fn try_draft_template_schedule_io_into_mapping(
    io: io::IoDraftTemplateSchedule,
) -> Result<core::DraftTemplateScheduleRestoreMap, EngineError> {
    let schedule_id =
        TemplateScheduleId::from_uuid(try_string_into_uuid(io.id, "draft_template_schedule.id")?);
    let draft_id = DraftTemplateScheduleId::from_uuid(try_string_into_uuid(
        io.draft_id,
        "draft_template_schedule.draft_id",
    )?);
    Ok(core::DraftTemplateScheduleRestoreMap {
        schedule_id,
        draft_id,
        name: io.name,
        note: io.note,
        start_time: io
            .start_time
            .map(|ts| try_naivetime_from_string(&ts, "draft_template_schedule.start_time"))
            .transpose()?,
        train_paths: try_from_json_string(&io.train_paths_json)?,
    })
}

pub(crate) fn try_draft_template_schedule_mapping_into_io(
    mapping: &core::DraftTemplateSchedulePersistMap,
) -> Result<io::IoDraftTemplateSchedule, EngineError> {
    Ok(io::IoDraftTemplateSchedule {
        id: mapping.schedule_id.as_uuid().to_string(),
        draft_id: mapping.draft_id.as_uuid().to_string(),
        name: mapping.name.clone(),
        note: mapping.note.clone(),
        start_time: mapping.start_time.map(|t| t.to_string()),
        train_paths_json: try_into_json_string(&mapping.train_paths)?,
    })
}
