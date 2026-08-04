use rusqlite::{params, Connection};
use todorailway_io::{IoDraftSchedule, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_draft_schedule(
    conn: &Connection,
    id: &str,
) -> Result<IoDraftSchedule, IoError> {
    let schedule = conn
        .query_row(
            "
        SELECT
            draft_id,
            schedule_id,
            schedule_version,
            schedule_name,
            note,
            is_archived,
            train_paths_json,
            tasks_json,
            start_time
        FROM
            draft_instance_schedule
        WHERE
            draft_id = ?
        ",
            params![id],
            |row| {
                Ok(IoDraftSchedule {
                    draft_id: row.get(0)?,
                    id: row.get(1)?,
                    version: row.get::<_, i64>(2).map(|v| v as u64)?,
                    name: row.get(3)?,
                    note: row.get(4)?,
                    is_archived: row.get(5)?,
                    train_paths_json: row.get(6)?,
                    tasks_json: row.get(7)?,
                    start_time: row.get(8)?,
                })
            },
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftSchedule)))?;

    Ok(schedule)
}
