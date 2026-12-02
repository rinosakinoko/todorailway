use std::str::FromStr;

use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    ExecutionEvent, ExecutionEventType, ExecutionState, IoError, IoErrorKind, IoOp, IoOpTarget,
    IoSchedule, ScheduleExecutionRestoreMetaData,
};

pub(in super::super) fn load_schedule_execution_by_execution_id(
    conn: &Connection,
    execution_id: &str,
) -> Result<
    (
        ScheduleExecutionRestoreMetaData,
        Vec<ExecutionEvent>,
        IoSchedule,
    ),
    IoError,
> {
    let mut meta_stmt = conn
        .prepare(
            "
            SELECT 
            -- schedule_execution -->
                se.execution_id,             -- 0
                se.schedule_id,              -- 1
                se.schedule_version,         -- 2
                se.execution_status,         -- 3
                se.started_at_unix_ms,      -- 4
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
            WHERE
                se.execution_id = ?
            ",
        )
        .map_err(internal_error_with_source)?;

    let execution_meta = meta_stmt
        .query_row(params![execution_id], |row| {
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
        .optional()
        .map_err(internal_error_with_source)?;

    let Some((exe_meta, schedule)) = execution_meta else {
        return Err(IoErrorKind::NotFound {
            source: None,
            details: Some(format!(
                "No schedule execution found for execution_id: {}",
                execution_id
            )),
        }
        .into_error(IoOp::Load(IoOpTarget::ScheduleAndExecutionData)));
    };

    let mut events_stmt = conn
        .prepare(
            "
            SELECT 
              event_id,             -- 0
              execution_id,         -- 1
              train_path_id,        -- 2
              timeline_element_id,  -- 3
              task_id,              -- 4
              event_type,           -- 5
              occurred_at_unix_ms   -- 6
            FROM
              execution_event
            WHERE 
              execution_id = ?
            ORDER BY
              event_sequence ASC
            ",
        )
        .map_err(internal_error_with_source)?;

    let events = events_stmt
        .query_map(params![exe_meta.execution_id], |row| {
            let event_type_row: String = row.get(5)?;
            let train_path_id: Option<String> = row.get(2)?;
            let timeline_element_id: Option<String> = row.get(3)?;
            let task_id: Option<String> = row.get(4)?;

            let event_type = ExecutionEventType::try_from_row(
                &event_type_row,
                train_path_id,
                timeline_element_id,
                task_id,
            )
            .map_err(|err| {
                rusqlite::Error::FromSqlConversionFailure(
                    5,                           // 複数columnが関わるけど、代表的なのを指定しておく
                    rusqlite::types::Type::Text, // Expected type
                    Box::new(err),               // Original error
                )
            })?;

            Ok(ExecutionEvent {
                event_id: row.get(0)?,
                occurred_at_unix_ms: row.get(6)?,
                event_type,
            })
        })
        .map_err(unsupported_storage_format_with_source)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(unsupported_storage_format_with_source)?;

    Ok((exe_meta, events, schedule))
}
fn internal_error_with_source(source: impl std::error::Error + Send + Sync + 'static) -> IoError {
    eprintln!("internal_error_with_source: {:?}", source);
    IoErrorKind::Internal {
        details: None,
        source: Some(Box::new(source)),
    }
    .into_error(IoOp::Load(IoOpTarget::Execution))
}
fn unsupported_storage_format_with_source(
    source: impl std::error::Error + Send + Sync + 'static,
) -> IoError {
    IoErrorKind::UnsupportedStorageFormat {
        source: Some(Box::new(source)),
        details: None,
    }
    .into_error(IoOp::Load(IoOpTarget::Execution))
}
