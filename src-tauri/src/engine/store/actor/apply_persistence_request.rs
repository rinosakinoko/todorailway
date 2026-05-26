use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use todorailway_io::{DispatcherSnapshot, IoError, PersistOp, PersistenceRequest};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

pub(super) fn apply_persistence_request(
    conn: &mut Connection,
    persistence_request: PersistenceRequest,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    // 永続化リクエストは、一度にすべてを正しく処理できないとデータが破損するので、全体を一つのトランザクションで処理する。
    let tx = conn.transaction().map_err(|e| IoError::Internal {
        details: format!("Failed to start transaction: {e}"),
    })?;

    {
        let schedule_key = persistence_request.schedule_key;

        persistence_request
            .ops
            .into_iter()
            .try_for_each(|op| match op {
                PersistOp::InsertDispatcherSnapshot(snapshot) => {
                    insert_dispatcher_snapshot(&tx, snapshot, saved_at_millis)
                }
                PersistOp::UpsertTimelineElementActual {
                    element_id,
                    start,
                    end,
                } => upsert_timeline_element_actual(
                    &tx,
                    UpsertTimelineElementActualParams {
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
                    &tx,
                    UpsertTaskCompletionParams {
                        schedule_key,
                        task_id,
                        completed_at,
                        saved_at_millis,
                    },
                ),
                PersistOp::Full { snapshot, actual } => {
                    insert_dispatcher_snapshot(&tx, snapshot, saved_at_millis)?;
                    actual.timeline_elements.into_iter().try_for_each(|elem| {
                        upsert_timeline_element_actual(
                            &tx,
                            UpsertTimelineElementActualParams {
                                schedule_key,
                                element_id: elem.0,
                                start: elem.1.start,
                                end: elem.1.end,
                                saved_at_millis,
                            },
                        )
                    })?;
                    actual.tasks_completed_at.into_iter().try_for_each(|task| {
                        upsert_task_completion(
                            &tx,
                            UpsertTaskCompletionParams {
                                schedule_key,
                                task_id: task.0,
                                completed_at: task.1,
                                saved_at_millis,
                            },
                        )
                    })
                }
            })?;
    }

    tx.commit().map_err(|e| IoError::Internal {
        details: format!("Failed to commit transaction: {e}"),
    })?;

    Ok(())
}

fn insert_dispatcher_snapshot(
    tx: &Transaction<'_>, // モジュール分割等を容易に行うため、ライフタイムパラメーターを明示しています。
    snapshot: DispatcherSnapshot,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    let DispatcherSnapshot {
        schedule_key,
        state,
    } = snapshot;

    // todo: インクリメントの採番について
    // 以下の実装だと、別プロセス／別ウィンドウ／別タブ等で同じDBを触ると破綻する。
    // 防ぐためには、採番とINSERTを一度のクエリで完了させる必要がある。
    // 例) `INSERT ... SELECT COALESCE(MAX(snapshot_version),0)+1 ...`
    // ただしMVPの現状は、actorでのみDBを触る前提で、かつactorはシングルスレッドで動かす想定なので、問題ないと判断している。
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

    Ok(())
}

// todo: 以下の関数は、INSERT OR REPLACE INTOで実装しています。
// しかし、これだと、実際には更新がなかった場合でも、saved_atが更新されてしまうなどの事故の可能性あり。
// これを防ぐためには、INSERT ... ON CONFLICT ... DO UPDATE SET ... WHERE ...のようなクエリを使用して、更新が必要な場合にのみsaved_atを更新する必要があります。
// ただ、mvpではこのまま行くぜ
struct UpsertTimelineElementActualParams {
    schedule_key: ScheduleKey,
    element_id: TimelineElementId,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    saved_at_millis: i64,
}
fn upsert_timeline_element_actual(
    tx: &Transaction<'_>,
    params: UpsertTimelineElementActualParams,
) -> Result<(), IoError> {
    tx.execute(
        "
        INSERT OR REPLACE INTO actual_timeline_element (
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
    tx: &Transaction<'_>,
    params: UpsertTaskCompletionParams,
) -> Result<(), IoError> {
    tx.execute(
        "
        INSERT OR REPLACE INTO actual_task (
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
