use crate::{
    EngineError, EngineOp,
    adapter::{
        try_from_json_string, try_string_into_uuid, try_template_train_path_io_into_mapping,
        try_timedelta_millis_into_timedelta, try_train_type_from_str,
    },
    error::MapErrIntoEngine,
};
use todorailway_contracts as cont;
use todorailway_core::edit_session as core;
use todorailway_io as io;

pub(crate) fn template_train_path_io_to_contract_view(
    io: io::IoTemplateTrainPath,
) -> Result<cont::TemplateTrainPathView, EngineError> {
    let map = try_template_train_path_io_into_mapping(io)?;
    let view: core::TemplateTrainPathView = TryInto::<core::TemplateTrainPathView>::try_into(map)
        .map_err_into_engine(EngineOp::LoadTemplateTrainPath)?;
    Ok(view)
}
