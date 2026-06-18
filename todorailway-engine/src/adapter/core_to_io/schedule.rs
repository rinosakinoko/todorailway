use todorailway_core::models::RawSchedule;
use todorailway_io::IoSchedule;

use crate::{
    EngineError, EngineOp, adapter::helper::try_into_json_string, error::InvariantViolatedError,
};

pub(crate) fn try_raw_schedule_into_io(raw: RawSchedule) -> Result<IoSchedule, EngineError> {
    Ok(IoSchedule {
        id: raw.id.to_string(),
        version: raw.version.value(),
        name: raw.name,
        note: raw.note,
        is_archived: raw.is_archived,
        updated_at: raw.updated_at.map(|dt| dt.timestamp_millis()),
        start_time: raw
            .train_paths
            .iter()
            .flat_map(|path| path.timeline_elements.iter())
            .map(|elem| elem.get_planned().0)
            .min()
            .ok_or(
                InvariantViolatedError {
                    source: None,
                    details:
                        "the Schedule has no TrainPaths or a TrainPath has no TimelineElements"
                            .to_string(),
                }
                .into_engine_error(EngineOp::DataParsing),
            )?
            .timestamp_millis(),
        train_paths_json: try_into_json_string(&raw.train_paths)?,
        tasks_json: try_into_json_string(&raw.tasks)?,
    })
}
