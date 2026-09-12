use rusqlite::Connection;
use todorailway_io::{IoDraftScheduleList, IoDraftScheduleSummary, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_draft_schedule_list(
    conn: &Connection,
) -> Result<IoDraftScheduleList, IoError> {
    let op = IoOp::Load(IoOpTarget::DraftScheduleList);
    let mut stmt = conn
        .prepare(
            "
        SELECT 
            draft_id,
            schedule_id,
            schedule_version,
            schedule_name,
            start_time
        FROM 
            draft_instance_schedule
        ",
        )
        .map_err(|e| internal_io_error(e, op))?;

    let summary_list = stmt
        .query_map([], |row| {
            Ok(IoDraftScheduleSummary {
                draft_schedule_id: row.get(0)?,
                schedule_id_source: row.get(1)?,
                version: row.get::<_, i64>(2).map(|v| v as u64)?,
                name: row.get(3)?,
                start_time_unix_ms: row.get(4)?,
            })
        })
        .map_err(|e| internal_io_error(e, op))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, op))?;

    Ok(IoDraftScheduleList {
        draft_schedules: summary_list,
    })
}
