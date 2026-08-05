use rusqlite::{params, Connection};
use todorailway_io::{IoDraftSchedule, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{internal_io_error, now_timestamp_millis};

pub(super) fn upsert_draft_schedule(
    conn: &mut Connection,
    schedule: &IoDraftSchedule,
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
            schedule.draft_id,
            schedule.id_source,
            schedule.version as i64,
            schedule.name,
            schedule.note,
            schedule.is_archived,
            schedule.train_paths_json,
            schedule.tasks_json,
            schedule.start_time,
            now_timestamp_millis(),
        ],
    )
    .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftSchedule)))?;

    Ok(())
}
