use rusqlite::{params, Connection, OptionalExtension};

use todorailway_io::{IoError, IoOp, IoOpTarget, IoSchedule};

use crate::engine::store::actor::{internal_io_error, load::not_found_error};

pub(in super::super) fn load_schedule_force(
    conn: &Connection,
    id: &str,
    version: Option<u64>,
) -> Result<IoSchedule, IoError> {
    let schedule = match version {
        Some(v) => load_with_version(conn, id, v)?,
        None => load_without_version(conn, id)?,
    };
    Ok(schedule)
}

fn load_without_version(conn: &Connection, id: &str) -> Result<IoSchedule, IoError> {
    let schedule = conn
        .query_row(
            "
        SELECT
            schedule_id, -- 1
            schedule_version, -- 2
            schedule_name, -- 3
            note, -- 4
            is_archived, -- 5
            train_paths_json, -- 6
            tasks_json, -- 7
            start_time, -- 8
            cached_duration_ms -- 9
        FROM 
            instance_schedule
        WHERE
            schedule_id = ?
        ORDER BY
            schedule_version DESC
        LIMIT 1
        ",
            params![id],
            |row| {
                Ok(IoSchedule {
                    id: row.get(0)?,
                    version: row.get::<_, i64>(1).map(|v| v as u64)?,
                    name: row.get(2)?,
                    note: row.get(3)?,
                    is_archived: row.get(4)?,
                    train_paths_json: row.get(5)?,
                    tasks_json: row.get(6)?,
                    start_time: row.get(7)?,
                    cached_duration_ms: row.get(8)?,
                })
            },
        )
        .optional()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::Schedule)))?
        .ok_or(not_found_error(IoOpTarget::Schedule, id))?;

    Ok(schedule)
}
fn load_with_version(conn: &Connection, id: &str, version: u64) -> Result<IoSchedule, IoError> {
    let schedule = conn
        .query_row(
            "
        SELECT
            schedule_id, -- 1
            schedule_version, -- 2
            schedule_name, -- 3
            note, -- 4
            is_archived, -- 5
            train_paths_json, -- 6
            tasks_json, -- 7
            start_time, -- 8
            cached_duration_ms -- 9
        FROM 
            instance_schedule
        WHERE
            schedule_id = ? AND schedule_version = ?
        ORDER BY
            schedule_version DESC
        LIMIT 1
        ",
            params![id, version as i64],
            |row| {
                Ok(IoSchedule {
                    id: row.get(0)?,
                    version: row.get::<_, i64>(1).map(|v| v as u64)?,
                    name: row.get(2)?,
                    note: row.get(3)?,
                    is_archived: row.get(4)?,
                    train_paths_json: row.get(5)?,
                    tasks_json: row.get(6)?,
                    start_time: row.get(7)?,
                    cached_duration_ms: row.get(8)?,
                })
            },
        )
        .optional()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::Schedule)))?
        .ok_or(not_found_error(IoOpTarget::Schedule, id))?;

    Ok(schedule)
}
