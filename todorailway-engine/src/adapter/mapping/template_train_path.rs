use todorailway_types::TemplateTrainPathId;

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_into_json_string, try_string_into_uuid,
        try_timedelta_millis_into_timedelta, try_train_type_from_str,
    },
};

use super::*;

pub(crate) fn try_template_train_path_io_into_mapping(
    io: io::IoTemplateTrainPath,
) -> Result<core::TemplateTrainPathRestoreMap, EngineError> {
    Ok(core::TemplateTrainPathRestoreMap {
        id: TemplateTrainPathId::from_uuid(try_string_into_uuid(io.id, "template_train_path.id")?),
        name: io.name,
        train_type: try_train_type_from_str(&io.train_type)?,
        cached_duration: try_timedelta_millis_into_timedelta(
            io.cached_duration_ms,
            "template_train_path.cached_duration",
        )?,
        timeline_elements: try_from_json_string(&io.timeline_elements_json)?,
    })
}

pub(crate) fn try_template_train_path_mapping_into_io(
    mapping: &core::TemplateTrainPathPersistMap,
) -> Result<io::IoTemplateTrainPath, EngineError> {
    Ok(io::IoTemplateTrainPath {
        id: mapping.id.as_uuid().to_string(),
        name: mapping.name.clone(),
        train_type: mapping.train_type.to_str().to_string(),
        timeline_elements_json: try_into_json_string(&mapping.timeline_elements)?,
        cached_duration_ms: mapping.cached_duration.num_milliseconds(),
    })
}
