use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

use crate::{
    EngineError,
    adapter::{try_from_json_string, try_string_into_uuid, try_timestamp_millis_into_datetime},
};

pub(crate) fn draft_schedule_io_to_contract_view(
    io: io::IoDraftSchedule,
) -> Result<cont::DraftScheduleView, EngineError> {
    Ok(cont::DraftScheduleView {
        schedule_key: (
            try_string_into_uuid(io.id_source, "draft_schedule.schedule_id")?,
            io.version,
        ),
        draft_id: try_string_into_uuid(io.draft_id, "draft_schedule.draft_id")?,
        name: io.name,
        note: io.note,
        is_archived: io.is_archived,
        start_time: try_timestamp_millis_into_datetime(io.start_time, "draft_schedule.start_time")?
            .into(),
        train_paths: try_from_json_string(&io.train_paths_json)?,
        tasks: try_from_json_string(&io.tasks_json)?,
    })
}
