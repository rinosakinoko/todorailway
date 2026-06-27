use todorailway_core::models::RawSchedule;
use todorailway_io::IoSchedule;
use todorailway_types::{ScheduleId, ScheduleVersionId};

use crate::{
    EngineError,
    adapter::helper::{
        try_from_json_string, try_string_into_uuid, try_timestamp_millis_into_datetime,
    },
};

pub(crate) fn try_io_schedule_into_raw(io: IoSchedule) -> Result<RawSchedule, EngineError> {
    Ok(RawSchedule {
        id: ScheduleId::from_uuid(try_string_into_uuid("rawschedule.id", io.id)?),
        version: ScheduleVersionId::from_value(io.version),
        name: io.name,
        note: io.note,
        is_archived: io.is_archived,
        updated_at: io
            .updated_at
            .map(|u| try_timestamp_millis_into_datetime("rawschedule.updated_at", u))
            .transpose()?,
        train_paths: try_from_json_string(&io.train_paths_json)?,
        tasks: try_from_json_string(&io.tasks_json)?,
    })
}
