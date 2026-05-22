use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{DispatcherSnapshot, IoError, PersistOp, PersistenceRequest};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

pub(super) fn apply_persistence_request(
    conn: &mut Connection,
    persistence_request: PersistenceRequest,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    let schedule_key = persistence_request.schedule_key;
    persistence_request
        .ops
        .into_iter()
        .try_for_each(|op| match op {
            PersistOp::InsertDispatcherSnapshot(snapshot) => {
                insert_dispatcher_snapshot(conn, snapshot, saved_at_millis)
            }
            PersistOp::UpsertTimelineElementActual {
                element_id,
                start,
                end,
            } => upsert_timeline_element_actual(
                conn,
                UpsetTimelineElementActualParams {
                    schedule_key,
                    element_id,
                    start,
                    end,
                    saved_at_millis,
                },
            ),
            PersistOp::UpsertTaskCompletion {
                task_id,
                completed_at,
            } => upsert_task_completion(
                conn,
                UpsertTaskCompletionParams {
                    schedule_key,
                    task_id,
                    completed_at,
                    saved_at_millis,
                },
            ),
        })
}

fn insert_dispatcher_snapshot(
    conn: &mut Connection,
    snapshot: DispatcherSnapshot,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    let DispatcherSnapshot {
        schedule_key,
        state,
    } = snapshot;

    let tx = conn.transaction().map_err(|e| IoError::Internal {
        details: format!("Failed to start transaction: {e}"),
    })?;

    {
        let latest_snapshot_version: Option<i64> = tx
            .query_row(
                "
            SELECT
              snapshot_version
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

        let new_snapshot_version = latest_snapshot_version.unwrap_or(0) + 1;

        tx.execute(
            "
            INSERT INTO schedule_snapshot (
              schedule_id, 
              schedule_version, 
              snapshot_version, 
              dispatcher_state_json,
              saved_at
            ) VALUES (?, ?, ?, ?, ?)
          ",
            params![
                schedule_key.schedule_uuid().to_string(),
                schedule_key.version_value(),
                new_snapshot_version,
                serde_json::to_string(&state).map_err(|e| IoError::BrokenDataDetected {
                    details: format!("Failed to serialize dispatcher state: {e}"),
                })?,
                saved_at_millis,
            ],
        )
        .map_err(|e| IoError::Internal {
            details: format!("Failed to insert snapshot: {e}"),
        })?;
    }

    tx.commit().map_err(|e| IoError::Internal {
        details: format!("Failed to commit transaction: {e}"),
    })?;

    Ok(())
}

struct UpsetTimelineElementActualParams {
    schedule_key: ScheduleKey,
    element_id: TimelineElementId,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    saved_at_millis: i64,
}
fn upsert_timeline_element_actual(
    conn: &mut Connection,
    params: UpsetTimelineElementActualParams,
) -> Result<(), IoError> {
    conn.execute(
        "
        INSERT OR REPLACE INTO timeline_element_actual (
            schedule_id,
            schedule_version,
            timeline_element_id,
            start_time,
            end_time,
            saved_at
        ) VALUES (?, ?, ?, ?, ?, ?)
   ",
        params![
            params.schedule_key.schedule_uuid().to_string(),
            params.schedule_key.version_value(),
            params.element_id.as_uuid().to_string(),
            params.start.timestamp_millis(),
            params.end.timestamp_millis(),
            params.saved_at_millis,
        ],
    )
    .map_err(|e| IoError::Internal {
        details: e.to_string(),
    })?;

    Ok(())
}

struct UpsertTaskCompletionParams {
    schedule_key: ScheduleKey,
    task_id: TaskId,
    completed_at: DateTime<Utc>,
    saved_at_millis: i64,
}
fn upsert_task_completion(
    conn: &mut Connection,
    params: UpsertTaskCompletionParams,
) -> Result<(), IoError> {
    conn.execute(
        "
        INSERT OR REPLACE INTO task_completion (
            schedule_id,
            schedule_version,
            task_id,
            completed_at,
            saved_at
        ) VALUES (?, ?, ?, ?, ?)
        ",
        params![
            params.schedule_key.schedule_uuid().to_string(),
            params.schedule_key.version_value(),
            params.task_id.as_uuid().to_string(),
            params.completed_at.timestamp_millis(),
            params.saved_at_millis,
        ],
    )
    .map_err(|e| IoError::Internal {
        details: e.to_string(),
    })?;
    Ok(())
}
