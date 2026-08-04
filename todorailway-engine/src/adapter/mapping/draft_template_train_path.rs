use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId};

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_into_json_string, try_string_into_uuid, try_train_type_from_str,
    },
};

use super::*;
pub(crate) fn try_draft_template_train_path_io_into_mapping(
    io: io::IoDraftTemplateTrainPath,
) -> Result<core::DraftTemplateTrainPathMapping, EngineError> {
    let train_path_id = TemplateTrainPathId::from_uuid(try_string_into_uuid(
        io.template_train_path_id,
        "draft_template_train_path.train_path_id",
    )?);
    let draft_id = DraftTemplateTrainPathId::from_uuid(try_string_into_uuid(
        io.draft_id,
        "draft_template_train_path.draft_id",
    )?);

    Ok(core::DraftTemplateTrainPathMapping {
        train_path_id,
        draft_id,
        name: io.name,
        train_type: io
            .train_type
            .map(|s| try_train_type_from_str(&s))
            .transpose()?,
        timeline_elements: try_from_json_string(&io.timeline_elements_json)?,
    })
}

pub(crate) fn try_draft_template_train_path_mapping_into_io(
    mapping: &core::DraftTemplateTrainPathMapping,
) -> Result<io::IoDraftTemplateTrainPath, EngineError> {
    Ok(io::IoDraftTemplateTrainPath {
        template_train_path_id: mapping.train_path_id.as_uuid().to_string(),
        draft_id: mapping.draft_id.as_uuid().to_string(),
        name: mapping.name.clone(),
        train_type: mapping.train_type.clone().map(|t| t.to_str().to_string()),
        timeline_elements_json: try_into_json_string(&mapping.timeline_elements)?,
    })
}
