use rusqlite::{params, Connection, OptionalExtension, Transaction};
use todorailway_io::{
    ActualDataKind, ActualTaskCompletion, ActualTimelineElement, DispatchPersistOp as PersistOp,
    DispatcherSnapshot, IoError, IoErrorKind, IoOp, ScheduleExecutionPersistMetaData,
};

pub(super) fn apply_dispatch_persistence_request(
    conn: &mut Connection,
    persistence_request: ScheduleExecutionPersistMetaData,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    // 永続化リクエストは、一度にすべてを正しく処理できないとデータが破損するので、全体を一つのトランザクションで処理する。
    let tx = conn.transaction().map_err(internal_error_with_source)?;

    {
        persistence_request
            .ops
            .into_iter()
            .try_for_each(|op| match op {
                PersistOp::InsertDispatcherSnapshot(snapshot) => {
                    insert_dispatcher_snapshot(&tx, snapshot, saved_at_millis)
                }
                PersistOp::UpsertTimelineElementActual(ActualTimelineElement {
                    element_id,
                    state_json,
                }) => upsert_timeline_element_actual(
                    &tx,
                    UpsertTimelineElementActualParams {
                        schedule_id: &persistence_request.schedule_id,
                        schedule_version: persistence_request.schedule_version,
                        element_id: &element_id,
                        state_json: &state_json,
                        saved_at_millis,
                    },
                ),
                PersistOp::UpsertTaskCompletion(ActualTaskCompletion {
                    task_id,
                    completed_at,
                }) => upsert_task_completion(
                    &tx,
                    UpsertTaskCompletionParams {
                        schedule_id: &persistence_request.schedule_id,
                        schedule_version: persistence_request.schedule_version,
                        task_id: &task_id,
                        completed_at,
                        saved_at_millis,
                    },
                ),
                PersistOp::Full { snapshot, actual } => {
                    insert_dispatcher_snapshot(&tx, snapshot, saved_at_millis)?;
                    actual.actuals.into_iter().try_for_each(|a| match a {
                        ActualDataKind::TimelineElement(elem) => upsert_timeline_element_actual(
                            &tx,
                            UpsertTimelineElementActualParams {
                                schedule_id: &persistence_request.schedule_id,
                                schedule_version: persistence_request.schedule_version,
                                element_id: &elem.element_id,
                                state_json: &elem.state_json,
                                saved_at_millis,
                            },
                        ),
                        ActualDataKind::TaskCompletion(task) => upsert_task_completion(
                            &tx,
                            UpsertTaskCompletionParams {
                                schedule_id: &persistence_request.schedule_id,
                                schedule_version: persistence_request.schedule_version,
                                task_id: &task.task_id,
                                completed_at: task.completed_at,
                                saved_at_millis,
                            },
                        ),
                    })
                }
            })?;
    }

    tx.commit().map_err(internal_error_with_source)?;

    Ok(())
}

fn insert_dispatcher_snapshot(
    tx: &Transaction<'_>, // モジュール分割等を容易に行うため、ライフタイムパラメーターを明示しています。
    snapshot: DispatcherSnapshot,
    saved_at_millis: i64,
) -> Result<(), IoError> {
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
            params![snapshot.schedule_id, snapshot.schedule_version as i64],
            |row| row.get(0),
        )
        .optional()
        .map_err(internal_error_with_source)?;

    let new_snapshot_version = latest_snapshot_version.unwrap_or(0) + 1;

    tx.execute(
        "
            INSERT INTO schedule_snapshot (
              schedule_id, 
              schedule_version, 
              snapshot_version, 
              dispatcher_state_json,
              saved_at_unix_ms
            ) VALUES (?, ?, ?, ?, ?)
          ",
        params![
            snapshot.schedule_id,
            snapshot.schedule_version as i64,
            new_snapshot_version,
            snapshot.state_json,
            saved_at_millis,
        ],
    )
    .map_err(internal_error_with_source)?;

    Ok(())
}

// todo: 以下の関数は、INSERT OR REPLACE INTOで実装しています。
// しかし、これだと、実際には更新がなかった場合でも、saved_atが更新されてしまうなどの事故の可能性あり。
// これを防ぐためには、INSERT ... ON CONFLICT ... DO UPDATE SET ... WHERE ...のようなクエリを使用して、更新が必要な場合にのみsaved_atを更新する必要があります。
// ただ、mvpではこのまま行くぜ
struct UpsertTimelineElementActualParams<'a> {
    schedule_id: &'a str,
    schedule_version: u64,
    element_id: &'a str,
    state_json: &'a str,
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
            state_json,
            saved_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?)
   ",
        params![
            params.schedule_id,
            params.schedule_version as i64,
            params.element_id,
            params.state_json,
            params.saved_at_millis,
        ],
    )
    .map_err(internal_error_with_source)?;

    Ok(())
}

struct UpsertTaskCompletionParams<'a> {
    schedule_id: &'a str,
    schedule_version: u64,
    task_id: &'a str,
    completed_at: i64,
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
            saved_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?)
        ",
        params![
            params.schedule_id,
            params.schedule_version as i64,
            params.task_id,
            params.completed_at,
            params.saved_at_millis,
        ],
    )
    .map_err(internal_error_with_source)?;
    Ok(())
}
fn internal_error_with_source(source: impl std::error::Error + Send + Sync + 'static) -> IoError {
    IoErrorKind::Internal {
        details: None,
        source: Some(Box::new(source)),
    }
    .into_error(IoOp::Persistence)
}
