use todorailway_core::models::ScheduleMapping;
use todorailway_io::IoSchedule;
use todorailway_types::{ScheduleId, ScheduleKey, ScheduleVersionId};

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_string_into_uuid, try_timedelta_millis_into_timedelta,
        try_timestamp_millis_into_datetime,
    },
};

pub(crate) fn try_io_schedule_into_mapping(io: IoSchedule) -> Result<ScheduleMapping, EngineError> {
    let key = {
        let id = ScheduleId::from_uuid(try_string_into_uuid(io.id, "schedule.id")?);
        let version = ScheduleVersionId::from_value(io.version);
        ScheduleKey::from_id_and_version(id, version)
    };
    Ok(ScheduleMapping {
        key,
        name: io.name,
        note: io.note,
        is_archived: io.is_archived,
        cached_duration: try_timedelta_millis_into_timedelta(
            io.cached_duration_ms,
            "schedule.cached_duration",
        )?,
        start_time: try_timestamp_millis_into_datetime(io.start_time, "rawschedule.start_time")?,
        train_paths: try_from_json_string(&io.train_paths_json)?,
        tasks: try_from_json_string(&io.tasks_json)?,
    })
}
