use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    ActualData, DispatchSessionInitData, DispatcherSnapshot, IoError, IoSchedule, RestoreTriplet,
};
use todorailway_types::ScheduleKey;

use crate::engine::store::db_models::{
    try_db_actual_data_into_io, DbActualTaskColumns, DbActualTimelineElementColumns,
    DbScheduleColumns,
};

pub(super) fn load_dispatch_session_init_latest(
    conn: &Connection,
    now: DateTime<Utc>,
) -> Result<DispatchSessionInitData, IoError> {
    let Some(io_schedule) = load_schedule_latest(conn, now)? else {
        return Ok(DispatchSessionInitData::NoSchedule);
    };

    let schedule_key = ScheduleKey::new(io_schedule.id, io_schedule.version);

    let actual = load_actual_data(conn, schedule_key)?;

    let snapshot = load_snapshot(conn, schedule_key)?;

    match (snapshot, actual) {
        (Some(snapshot), Some(actual)) => Ok(DispatchSessionInitData::Restorable(RestoreTriplet {
            schedule: io_schedule,
            snapshot,
            actual,
        })),
        (None, None) => Ok(DispatchSessionInitData::ScheduleWithoutRestoration(
            io_schedule,
        )),
        (None, Some(_)) => Err(IoError::BrokenDataDetected {
            details: "Actual data exists without snapshot".to_string(),
        }),
        (Some(_), None) => Err(IoError::BrokenDataDetected {
            details: "Snapshot exists without actual data".to_string(),
        }),
    }
}

fn load_schedule_latest(
    conn: &Connection,
    now: DateTime<Utc>,
) -> Result<Option<IoSchedule>, IoError> {
    let schedule_columns = conn
        .query_row(
            "
            SELECT 
              schedule_id, 
              schedule_version,
              schedule_name,
              note,
              is_archived,
              updated_at,
              train_paths_json,
              tasks_json
            FROM
              instance_schedule
            WHERE 
              is_archived = 0
            ORDER BY
              start_time ASC  -- とりあえずは、archiveされていないもののうち、最も過去のものを選ぶ。本日分と明日分とかの運用を想定。暫定。
            LIMIT 1
            ",
            [],
            |row| {
                Ok(DbScheduleColumns {
                    id: row.get(0)?,
                    version: row.get(1)?,
                    name: row.get(2)?,
                    note: row.get(3)?,
                    is_archived: row.get(4)?,
                    updated_at: row.get(5)?,
                    train_paths_json: row.get(6)?,
                    tasks_json: row.get(7)?,
                })
            },
        ).optional()
        .map_err(|e| IoError::Internal {
            details: e.to_string(),
        })?;

    schedule_columns.map(IoSchedule::try_from).transpose()
}

fn load_actual_data(
    conn: &Connection,
    schedule_key: ScheduleKey,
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
        .map_err(|e| IoError::Internal {
            details: format!("Failed to prepare timeline element query: {e}"),
        })?;

    let actual_timeline_elements = elem_stmt
        .query_map(
            params![
                schedule_key.schedule_uuid().to_string(),
                schedule_key.version_value(),
            ],
            |row| {
                Ok(DbActualTimelineElementColumns {
                    timeline_element_id: row.get(0)?,
                    start_time: row.get(1)?,
                    end_time: row.get(2)?,
                })
            },
        )
        .map_err(|e| IoError::UnsupportedStorageFormat {
            details: e.to_string(),
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| IoError::Internal {
            details: e.to_string(),
        })?;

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
        .map_err(|e| IoError::Internal {
            details: format!("Failed to prepare task query: {e}"),
        })?;

    let actual_tasks = task_stmt
        .query_map(
            params![
                schedule_key.schedule_uuid().to_string(),
                schedule_key.version_value(),
            ],
            |row| {
                Ok(DbActualTaskColumns {
                    task_id: row.get(0)?,
                    completed_at: row.get(1)?,
                })
            },
        )
        .map_err(|e| IoError::UnsupportedStorageFormat {
            details: e.to_string(),
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| IoError::Internal {
            details: e.to_string(),
        })?;

    if actual_timeline_elements.is_empty() && actual_tasks.is_empty() {
        return Ok(None);
    }

    let actual = try_db_actual_data_into_io(schedule_key, actual_timeline_elements, actual_tasks)?;

    Ok(Some(actual))
}

fn load_snapshot(
    conn: &Connection,
    schedule_key: ScheduleKey,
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
            params![
                schedule_key.schedule_uuid().to_string(),
                schedule_key.version_value(),
            ],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| IoError::Internal {
            details: e.to_string(),
        })?;

    if let Some(state_json) = state_json {
        let snapshot = DispatcherSnapshot {
            schedule_key,
            state: serde_json::from_str(&state_json).map_err(|e| IoError::BrokenDataDetected {
                details: format!("dispatcher_state couldn't be parsed: {e}"),
            })?,
        };
        Ok(Some(snapshot))
    } else {
        Ok(None)
    }
}
