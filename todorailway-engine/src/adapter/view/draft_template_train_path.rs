use crate::{
    EngineError,
    adapter::{try_from_json_string, try_string_into_uuid, try_train_type_from_str},
};
use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

pub(crate) fn draft_template_train_path_io_to_contract_view(
    io: io::IoDraftTemplateTrainPath,
) -> Result<cont::DraftTemplateTrainPathView, EngineError> {
    Ok(cont::DraftTemplateTrainPathView {
        draft_id: try_string_into_uuid(io.draft_id, "draft_template_train_path.draft_id")?,
        train_path_id: try_string_into_uuid(
            io.id_source,
            "draft_template_train_path.train_path_id",
        )?,
        name: io.name,
        train_type: try_train_type_from_str(&io.train_type)?,
        timeline_elements: try_from_json_string(&io.timeline_elements_json)?,
    })
}
