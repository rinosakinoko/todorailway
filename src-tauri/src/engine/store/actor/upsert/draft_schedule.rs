use rusqlite::{params, Connection};
use todorailway_io::{IoDraftSchedule, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{internal_io_error, now_timestamp_millis};

pub(super) fn upsert_draft_schedule(
    conn: &mut Connection,
    sche: &IoDraftSchedule,
) -> Result<(), IoError> {
    conn.execute(
        "
        INSERT OR REPLACE INTO draft_instance_schedule (
            draft_id,
            schedule_id,
            schedule_version,
            schedule_name,
            note,
            is_archived,
            train_paths_json,
            tasks_json,
            start_time,
            updated_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
   ",
        params![
            sche.draft_id,
            sche.schedule_id,
            sche.version as i64,
            sche.name,
            sche.note,
            sche.is_archived,
            sche.train_paths_json,
            sche.tasks_json,
            sche.start_time,
            now_timestamp_millis(),
        ],
    )
    .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftSchedule)))?;

    Ok(())
}
