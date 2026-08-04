use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    ActualData, ActualDataKind, ActualTaskCompletion, ActualTimelineElement,
    DispatchSessionInitData, DispatcherSnapshot, IoError, IoErrorKind, IoOp, IoOpTarget,
    IoSchedule, RestoreTriplet,
};

pub(in super::super) fn load_next_available_dispatch_session_init(
    conn: &Connection,
) -> Result<DispatchSessionInitData, IoError> {
    let Some(io_schedule) = load_next_available_schedule(conn)? else {
        return Ok(DispatchSessionInitData::NoSchedule);
    };

    let actual = load_actual_data(conn, &io_schedule.id, io_schedule.version)?;

    let snapshot = load_snapshot(conn, &io_schedule.id, io_schedule.version)?;

    match (snapshot, actual) {
        (Some(snapshot), Some(actual)) => Ok(DispatchSessionInitData::Restorable(RestoreTriplet {
            schedule: io_schedule,
            snapshot,
            actual,
        })),
        (Some(snapshot), None) => Ok(DispatchSessionInitData::Restorable(RestoreTriplet {
            actual: ActualData {
                schedule_id: io_schedule.id.clone(),
                schedule_version: io_schedule.version,
                actuals: vec![],
            },
            schedule: io_schedule,
            snapshot,
        })),
        (None, None) => Ok(DispatchSessionInitData::ScheduleWithoutRestoration(
            io_schedule,
        )),
        (None, Some(actual)) => Err(IoError {
            op: IoOp::Load(IoOpTarget::Schedule),
            kind: IoErrorKind::BrokenDataDetected {
                source: None,
                details: Some(format!("Actual data without Snapshot: {:?}", actual)),
            },
        }),
    }
}

fn load_next_available_schedule(conn: &Connection) -> Result<Option<IoSchedule>, IoError> {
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
              is_archived = 0
            ORDER BY
              start_time ASC,
              schedule_version DESC
            LIMIT 1
            ",
        [],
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

fn load_actual_data(
    conn: &Connection,
    schedule_id: &str,
    schedule_version: u64,
) -> Result<Option<ActualData>, IoError> {
    let mut elem_stmt = conn
        .prepare(
            "
            SELECT 
              timeline_element_id,
              state_json
            FROM
              actual_timeline_element
            WHERE 
              schedule_id = ? AND schedule_version = ?
            ",
        )
        .map_err(internal_error_with_source)?;

    let actual_timeline_elements = elem_stmt
        .query_map(params![schedule_id, schedule_version as i64], |row| {
            Ok(ActualTimelineElement {
                element_id: row.get(0)?,
                state_json: row.get(1)?,
            }
            .into())
        })
        .map_err(unsupported_storage_format_with_source)?;

    let mut task_stmt = conn
        .prepare(
            "
            SELECT
              task_id,
              completed_at
            FROM
              actual_task
            WHERE
              schedule_id = ? AND schedule_version = ?
            ",
        )
        .map_err(internal_error_with_source)?;

    let actual_tasks = task_stmt
        .query_map(params![schedule_id, schedule_version as i64], |row| {
            Ok(ActualTaskCompletion {
                task_id: row.get(0)?,
                completed_at: row.get(1)?,
            }
            .into())
        })
        .map_err(unsupported_storage_format_with_source)?;

    let actual_data = actual_timeline_elements
        .chain(actual_tasks)
        .collect::<Result<Vec<ActualDataKind>, _>>()
        .map_err(unsupported_storage_format_with_source)?;

    if actual_data.is_empty() {
        Ok(None)
    } else {
        Ok(Some(ActualData {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            actuals: actual_data,
        }))
    }
}

fn load_snapshot(
    conn: &Connection,
    schedule_id: &str,
    schedule_version: u64,
) -> Result<Option<DispatcherSnapshot>, IoError> {
    let state_json: Option<String> = conn
        .query_row(
            "
            SELECT 
              dispatcher_state_json
            FROM
              schedule_snapshot
            WHERE 
                schedule_id = ? AND schedule_version = ?
            ORDER BY
              snapshot_version DESC
            LIMIT 1
            ",
            params![schedule_id, schedule_version as i64],
            |row| row.get(0),
        )
        .optional()
        .map_err(internal_error_with_source)?;

    if let Some(state_json) = state_json {
        let snapshot = DispatcherSnapshot {
            schedule_id: schedule_id.to_string(),
            schedule_version,
            state_json,
        };
        Ok(Some(snapshot))
    } else {
        Ok(None)
    }
}

fn internal_error_with_details(details: &str) -> IoError {
    IoErrorKind::Internal {
        details: Some(details.to_string()),
        source: None,
    }
    .into_error(IoOp::Load(IoOpTarget::Schedule))
}
fn internal_error_with_source(source: impl std::error::Error + Send + Sync + 'static) -> IoError {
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
