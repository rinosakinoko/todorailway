use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    ActualData, ActualDataKind, ActualTaskCompletion, ActualTimelineElement,
    DispatchSessionInitData, DispatcherSnapshot, IoError, IoSchedule, RestoreTriplet,
};

pub(super) fn load_next_available_dispatch_session_init(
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
        (None, Some(_)) => Err(IoError::BrokenDataDetected {
            details: "Actual data exists without snapshot".to_string(),
            source: None,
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
              updated_at,
              train_paths_json,
              tasks_json,
              start_time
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
                updated_at: row.get(5)?,
                train_paths_json: row.get(6)?,
                tasks_json: row.get(7)?,
                start_time: row.get(8)?,
            })
        },
    )
    .optional()
    .map_err(|e| IoError::LoadFailed(Box::new(e)))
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
              start_time,
              end_time
            FROM
              actual_timeline_element
            WHERE 
              schedule_id = ? AND schedule_version = ?
            ",
        )
        .map_err(|e| IoError::LoadFailed(Box::new(e)))?;

    let actual_timeline_elements = elem_stmt
        .query_map(params![schedule_id, schedule_version as i64], |row| {
            Ok(ActualTimelineElement {
                timeline_element_id: row.get(0)?,
                start_time: row.get(1)?,
                end_time: row.get(2)?,
            }
            .into())
        })
        .map_err(|e| IoError::UnsupportedStorageFormat(Box::new(e)))?;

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
        .map_err(|e| IoError::LoadFailed(Box::new(e)))?;

    let actual_tasks = task_stmt
        .query_map(params![schedule_id, schedule_version as i64], |row| {
            Ok(ActualTaskCompletion {
                task_id: row.get(0)?,
                completed_at: row.get(1)?,
            }
            .into())
        })
        .map_err(|e| IoError::UnsupportedStorageFormat(Box::new(e)))?;

    let actual_data = actual_timeline_elements
        .chain(actual_tasks)
        .collect::<Result<Vec<ActualDataKind>, _>>()
        .map_err(|e| IoError::UnsupportedStorageFormat(Box::new(e)))?;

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
        .map_err(|e| IoError::LoadFailed(Box::new(e)))?;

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
