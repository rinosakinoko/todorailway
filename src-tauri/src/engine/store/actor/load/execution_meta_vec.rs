use std::str::FromStr;

use rusqlite::{params, Connection};
use todorailway_io::{
    ExecutionState, IoError, IoErrorKind, IoOp, IoOpTarget, IoSchedule,
    ScheduleExecutionRestoreMetaData,
};

pub(in super::super) fn load_execution_meta_vec(
    conn: &Connection,
    search_start_unix_ms: i64,
    search_end_unix_ms: i64,
) -> Result<Vec<(ScheduleExecutionRestoreMetaData, IoSchedule)>, IoError> {
    let mut meta_stmt = conn
        .prepare(
            "
            SELECT 
            -- schedule_execution -->
                se.execution_id,             -- 0
                se.schedule_id,              -- 1
                se.schedule_version,         -- 2
                se.execution_status,         -- 3
                se.started_at_unix_ms,       -- 4
                se.finished_at_unix_ms,      -- 5
            -- instance_schedule -->
                isc.schedule_id,             -- 6
                isc.schedule_version,        -- 7
                isc.schedule_name,           -- 8
                isc.note,                    -- 9
                isc.is_archived,             -- 10
                isc.train_paths_json,        -- 11
                isc.tasks_json,              -- 12
                isc.start_time,              -- 13
                isc.cached_duration_ms       -- 14
            FROM
                schedule_execution AS se
            INNER JOIN 
                instance_schedule AS isc
                ON se.schedule_id = isc.schedule_id 
                AND se.schedule_version = isc.schedule_version
            WHERE -- WHERE句はJOINの後に書く必要がある
                (? <= se.finished_at_unix_ms OR se.finished_at_unix_ms IS NULL) 
                AND se.started_at_unix_ms <= ?
            ORDER BY
                se.started_at_unix_ms ASC
            ",
        )
        .map_err(internal_error_with_source)?;

    let execution_meta = meta_stmt
        .query_map(params![search_start_unix_ms, search_end_unix_ms], |row| {
            let state = row
                .get::<_, String>(3)
                .map(|s| ExecutionState::from_str(&s))?
                .map_err(|err| {
                    rusqlite::Error::FromSqlConversionFailure(
                        3,                           // Column index
                        rusqlite::types::Type::Text, // Expected type
                        Box::new(err),               // Original error
                    )
                })?;
            Ok((
                ScheduleExecutionRestoreMetaData {
                    execution_id: row.get(0)?,
                    schedule_id: row.get(1)?,
                    schedule_version: row.get::<_, i64>(2).map(|v| v as u64)?,
                    state,
                    started_at_unix_ms: row.get(4)?,
                    finished_at_unix_ms: row.get(5)?,
                },
                IoSchedule {
                    id: row.get(6)?,
                    version: row.get::<_, i64>(7).map(|v| v as u64)?,
                    name: row.get(8)?,
                    note: row.get(9)?,
                    is_archived: row.get(10)?,
                    train_paths_json: row.get(11)?,
                    tasks_json: row.get(12)?,
                    start_time: row.get(13)?,
                    cached_duration_ms: row.get(14)?,
                },
            ))
        })
        .map_err(internal_error_with_source)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal_error_with_source)?;
    Ok(execution_meta)
}
fn internal_error_with_source(source: impl std::error::Error + Send + Sync + 'static) -> IoError {
    eprintln!("internal_error_with_source: {:?}", source);
    IoErrorKind::Internal {
        details: None,
        source: Some(Box::new(source)),
    }
    .into_error(IoOp::Load(IoOpTarget::Execution))
}
