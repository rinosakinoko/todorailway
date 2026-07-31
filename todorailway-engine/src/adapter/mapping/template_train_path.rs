use std::str::FromStr;

use todorailway_types::{TemplateTrainPathId, TrainType};

use crate::{
    EngineError, EngineErrorKind, EngineOp,
    adapter::helper::{
        try_from_json_string, try_string_into_uuid, try_timedelta_millis_into_timedelta,
    },
    error::OtherError,
};

use super::*;

pub(crate) fn try_template_train_path_io_into_mapping(
    io: io::IoTemplateTrainPath,
) -> Result<core::TemplateTrainPathRestoreMap, EngineError> {
    Ok(core::TemplateTrainPathRestoreMap {
        id: TemplateTrainPathId::from_uuid(try_string_into_uuid(io.id, "template_train_path.id")?),
        name: io.name,
        train_type: TrainType::from_str(&io.train_type).map_err(|e| EngineError {
            op: EngineOp::DataParsing,
            kind: EngineErrorKind::CorruptedData,
            source: Box::new(OtherError {
                details: format!("template_train_path.train_type: {}", e),
            }),
        })?,
        cached_duration: try_timedelta_millis_into_timedelta(
            io.cached_duration_ms,
            "template_train_path.cached_duration",
        )?,
        timeline_elements: try_from_json_string(&io.timeline_elements_json)?,
    })
}
