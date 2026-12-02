use std::str::FromStr;

use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    ExecutionEvent, ExecutionEventType, ExecutionState, IoError, IoErrorKind, IoOp, IoOpTarget,
    IoSchedule, ScheduleAndExecutionData, ScheduleExecutionRestoreMetaData,
};

pub(in super::super) fn load_dispatch_session_init(
    conn: &Connection,
    schedule_id: &str,
) -> Result<ScheduleAndExecutionData, IoError> {
    let op = IoOp::Load(IoOpTarget::ScheduleAndExecutionData);
    let Some(io_schedule) = load_schedule(conn, schedule_id)? else {
        return Err(IoErrorKind::NotFound {
            source: None,
            details: Some("Schedule not found".to_string()),
        }
        .into_error(op));
    };
    if io_schedule.is_archived {
        return Err(IoErrorKind::AlreadyArchived {
            source: None,
            details: Some("Schedule is archived".to_string()),
        }
        .into_error(op));
    }

    let execution = load_execution(conn, &io_schedule.id, io_schedule.version)?;

    Ok(ScheduleAndExecutionData {
        schedule: io_schedule,
        execution,
    })
}

fn load_schedule(conn: &Connection, schedule_id: &str) -> Result<Option<IoSchedule>, IoError> {
    conn.query_row(
        "
            SELECT 
              schedule_id, 
              schedule_version,
              schedule_name,
              note,
              is_archived,
              train_paths_json,
              tasks_json,
              start_time,
              cached_duration_ms
            FROM
              instance_schedule
            WHERE 
              schedule_id = ?
            ORDER BY
              schedule_version DESC
            LIMIT 1
            ",
        [schedule_id],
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
    .map_err(internal_error_with_source)
}

fn load_execution(
    conn: &Connection,
    schedule_id: &str,
    schedule_version: u64,
) -> Result<Option<(ScheduleExecutionRestoreMetaData, Vec<ExecutionEvent>)>, IoError> {
    let mut meta_stmt = conn
        .prepare(
            "
            SELECT 
              execution_id,
              schedule_id,
              schedule_version,
              execution_status,
              started_at_unix_ms,
              finished_at_unix_ms
            FROM
              schedule_execution
            WHERE 
              schedule_id = ? AND schedule_version = ?
            ",
        )
        .map_err(internal_error_with_source)?;

    let execution_meta = meta_stmt
        .query_row(params![schedule_id, schedule_version as i64], |row| {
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
            Ok(ScheduleExecutionRestoreMetaData {
                execution_id: row.get(0)?,
                schedule_id: row.get(1)?,
                schedule_version: row.get::<_, i64>(2).map(|v| v as u64)?,
                state,
                started_at_unix_ms: row.get(4)?,
                finished_at_unix_ms: row.get(5)?,
            })
        })
        .optional()
        .map_err(unsupported_storage_format_with_source)?;

    let Some(execution_meta) = execution_meta else {
        return Ok(None);
    };

    let events = load_events(&execution_meta.execution_id, conn)?;
    Ok(Some((execution_meta, events)))
}

fn load_events(execution_id: &str, conn: &Connection) -> Result<Vec<ExecutionEvent>, IoError> {
    let mut event_stmt = conn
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

    let events = event_stmt
        .query_map(params![execution_id], |row| {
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

    Ok(events)
}

fn internal_error_with_source(source: impl std::error::Error + Send + Sync + 'static) -> IoError {
    eprintln!("internal_error_with_source: {:?}", source);
    IoErrorKind::Internal {
        details: None,
        source: Some(Box::new(source)),
    }
    .into_error(IoOp::Load(IoOpTarget::Schedule))
}

fn unsupported_storage_format_with_source(
    source: impl std::error::Error + Send + Sync + 'static,
) -> IoError {
    IoErrorKind::UnsupportedStorageFormat {
        source: Some(Box::new(source)),
        details: None,
    }
    .into_error(IoOp::Load(IoOpTarget::Schedule))
}
