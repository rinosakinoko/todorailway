use todorailway_types::{TemplateScheduleId, TemplateTrainPathId};

use crate::{
    EngineError,
    adapter::helper::{
        try_naivetime_from_string, try_string_into_uuid, try_timedelta_millis_into_timedelta,
    },
};

use super::*;

pub(crate) fn try_template_schedule_io_into_mapping(
    io: io::IoTemplateScheduleForRestore,
) -> Result<core::TemplateScheduleRestoreMap, EngineError> {
    let id = TemplateScheduleId::from_uuid(try_string_into_uuid(io.id, "template_schedule.id")?);

    let train_paths = io
        .train_paths
        .into_iter()
        .map(try_path_or_space_io_into_mapping)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(core::TemplateScheduleRestoreMap {
        id,
        name: io.name,
        note: io.note,
        train_paths,
        start_time: try_naivetime_from_string(&io.start_time)?,
        cached_duration: try_timedelta_millis_into_timedelta(
            io.cached_duration_ms,
            "template_schedule.cached_duration",
        )?,
    })
}

fn try_path_or_space_io_into_mapping(
    io: io::IoTemplateTrainPathOrSpaceTimeForRestore,
) -> Result<core::TemplateTrainPathOrSpaceTimeRestoreMap, EngineError> {
    type Io = io::IoTemplateTrainPathOrSpaceTimeForRestore;
    type Core = core::TemplateTrainPathOrSpaceTimeRestoreMap;
    match io {
        Io::TrainPath(p) => Ok(Core::TrainPath(try_template_train_path_io_into_mapping(p)?)),
        Io::SpaceTime(d) => Ok(Core::SpaceTime(try_timedelta_millis_into_timedelta(
            d,
            "template_schedule.train_paths.space_time",
        )?)),
        Io::DeletedTrainPath(p) => Ok(Core::DeletedTrainPath(TemplateTrainPathId::from_uuid(
            try_string_into_uuid(p, "template_schedule.train_paths.deleted_train_path")?,
        ))),
    }
}

pub(crate) fn try_template_schedule_mapping_into_io(
    mapping: &core::TemplateSchedulePersistMap,
) -> Result<io::IoTemplateScheduleForPersistence, EngineError> {
    let train_paths = mapping
        .train_paths
        .iter()
        .map(try_path_or_space_mapping_into_io)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(io::IoTemplateScheduleForPersistence {
        id: mapping.id.as_uuid().to_string(),
        name: mapping.name.clone(),
        note: mapping.note.clone(),
        train_paths,
        start_time: mapping.start_time.to_string(),
        cached_duration_ms: mapping.cached_duration.num_milliseconds(),
    })
}
fn try_path_or_space_mapping_into_io(
    core: &core::TemplateTrainPathOrSpaceTimePersistMap,
) -> Result<io::IoTemplateTrainPathOrSpaceTimeForPersistence, EngineError> {
    type Core = core::TemplateTrainPathOrSpaceTimePersistMap;
    type Io = io::IoTemplateTrainPathOrSpaceTimeForPersistence;
    match core {
        Core::TrainPath(p) => Ok(Io::TrainPath(p.id.as_uuid().to_string())),
        Core::SpaceTime(d) => Ok(Io::SpaceTime(d.num_milliseconds())),
    }
}
