use todorailway_types::{DraftTemplateScheduleId, TemplateScheduleId, TemplateTrainPathId};

use crate::{
    EngineError,
    adapter::helper::{
        try_naivetime_from_string, try_string_into_uuid, try_timedelta_millis_into_timedelta,
    },
};

use super::*;

pub(crate) fn try_draft_template_schedule_io_into_mapping(
    io: io::IoDraftTemplateScheduleForRestore,
) -> Result<core::DraftTemplateScheduleRestoreMap, EngineError> {
    let schedule_id = TemplateScheduleId::from_uuid(try_string_into_uuid(
        io.id_source,
        "draft_template_schedule.id",
    )?);
    let draft_id = DraftTemplateScheduleId::from_uuid(try_string_into_uuid(
        io.draft_id,
        "draft_template_schedule.draft_id",
    )?);

    let train_paths = io
        .train_paths
        .into_iter()
        .map(try_path_or_space_io_into_mapping)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(core::DraftTemplateScheduleRestoreMap {
        id_source: schedule_id,
        draft_id,
        name: io.name,
        note: io.note,
        start_time: io
            .start_time
            .map(|ts| try_naivetime_from_string(&ts))
            .transpose()?,
        train_paths,
    })
}

fn try_path_or_space_io_into_mapping(
    io: io::IoTemplateTrainPathOrSpaceTimeForDraftRestore,
) -> Result<core::TemplateTrainPathOrSpaceTimeForDraftRestoreMap, EngineError> {
    type Io = io::IoTemplateTrainPathOrSpaceTimeForDraftRestore;
    type Core = core::TemplateTrainPathOrSpaceTimeForDraftRestoreMap;
    match io {
        Io::TrainPath(p) => Ok(Core::TrainPath(try_template_train_path_io_into_mapping(p)?)),
        Io::SpaceTime(d) => Ok(Core::SpaceTime(try_timedelta_millis_into_timedelta(
            d,
            "draft_template_schedule.train_paths.space_time",
        )?)),
        Io::DeletedTrainPath(p) => Ok(Core::DeletedTrainPath(TemplateTrainPathId::from_uuid(
            try_string_into_uuid(p, "draft_template_schedule.train_paths.deleted_train_path")?,
        ))),
    }
}

pub(crate) fn try_draft_template_schedule_mapping_into_io(
    mapping: &core::DraftTemplateSchedulePersistMap,
) -> Result<io::IoDraftTemplateScheduleForPersistence, EngineError> {
    let train_paths = mapping
        .train_paths
        .iter()
        .map(try_path_or_space_mapping_into_io)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(io::IoDraftTemplateScheduleForPersistence {
        id_source: mapping.id_source.as_uuid().to_string(),
        draft_id: mapping.draft_id.as_uuid().to_string(),
        name: mapping.name.clone(),
        note: mapping.note.clone(),
        start_time: mapping.start_time.map(|t| t.to_string()),
        train_paths,
    })
}

fn try_path_or_space_mapping_into_io(
    core: &core::TemplateTrainPathOrSpaceTimeForDraftPersistMap,
) -> Result<io::IoTemplateTrainPathOrSpaceTimeForDraftPersistence, EngineError> {
    type Core = core::TemplateTrainPathOrSpaceTimeForDraftPersistMap;
    type Io = io::IoTemplateTrainPathOrSpaceTimeForDraftPersistence;
    match core {
        Core::TrainPath(p) => Ok(Io::TrainPath(p.as_uuid().to_string())),
        Core::SpaceTime(d) => Ok(Io::SpaceTime(d.num_milliseconds())),
        Core::DeletedTrainPath(p) => Ok(Io::DeletedTrainPath(p.as_uuid().to_string())),
    }
}
