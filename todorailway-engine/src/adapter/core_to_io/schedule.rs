use todorailway_core::models::ScheduleMapping;
use todorailway_io::IoSchedule;

use crate::{EngineError, adapter::helper::try_into_json_string};

pub(crate) fn try_schedule_mapping_into_io(
    mapping: ScheduleMapping,
) -> Result<IoSchedule, EngineError> {
    Ok(IoSchedule {
        id: mapping.key.id().to_string(),
        version: mapping.key.version().value(),
        name: mapping.name,
        note: mapping.note,
        is_archived: mapping.is_archived,
        start_time: mapping.start_time.timestamp_millis(),
        cached_duration_ms: mapping.cached_duration.num_milliseconds(),
        train_paths_json: try_into_json_string(&mapping.train_paths)?,
        tasks_json: try_into_json_string(&mapping.tasks)?,
    })
}
