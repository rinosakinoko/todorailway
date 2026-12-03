use rusqlite::{params, Connection, OptionalExtension, Transaction};
use todorailway_io::{
    DispatchPersistOp as PersistOp, ExecutionEvent, IoError, IoErrorKind, IoOp,
    ScheduleExecutionPersistMetaData,
};

pub(super) fn apply_dispatch_persistence_request(
    conn: &mut Connection,
    meta: ScheduleExecutionPersistMetaData,
    events: Vec<ExecutionEvent>,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    // 永続化リクエストは、一度にすべてを正しく処理できないとデータが破損するので、全体を一つのトランザクションで処理する。
    let tx = conn.transaction().map_err(internal_error_with_source)?;

    match meta.operation {
        PersistOp::OverwriteAllEvents => {
            // メタデータはすべて書き換え
            overwrite_execution_meta(&tx, &meta, saved_at_millis)?;

            // イベントはすべて削除してから書き込み
            clear_execution_events(&tx, &meta.execution_id)?;
            events.into_iter().enumerate().try_for_each(|(i, e)| {
                upsert_execution_event(&tx, &e, &meta.execution_id, (i as i64) + 1, saved_at_millis)
            })?;
        }
        PersistOp::UpsertEvents => {
            insert_or_ignore_execution_meta(&tx, &meta, saved_at_millis)?;

            // イベントは、最後のシーケンス番号を取得してから、シーケンス番号を付与して書き込み
            let last_sequence = load_last_event_sequence(&tx, &meta.execution_id)?;
            events.into_iter().enumerate().try_for_each(|(i, e)| {
                upsert_execution_event(
                    &tx,
                    &e,
                    &meta.execution_id,
                    last_sequence + (i as i64) + 1,
                    saved_at_millis,
                )
            })?;
        }
    }

    tx.commit().map_err(internal_error_with_source)?;

    Ok(())
}

fn overwrite_execution_meta(
    tx: &Transaction<'_>,
    meta: &ScheduleExecutionPersistMetaData,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    tx.execute(
        "
        INSERT OR REPLACE INTO schedule_execution (
            execution_id,
            schedule_id,
            schedule_version,
            execution_status,
            started_at_unix_ms,
            finished_at_unix_ms,
            saved_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?, ?, ?)
        ",
        params![
            meta.execution_id,
            meta.schedule_id,
            meta.schedule_version as i64,
            meta.state.as_str(),
            meta.started_at_unix_ms,
            meta.finished_at_unix_ms,
            saved_at_millis
        ],
    )
    .map_err(internal_error_with_source)?;

    Ok(())
}

fn load_last_event_sequence(tx: &Transaction<'_>, execution_id: &str) -> Result<i64, IoError> {
    let last_sequence: Option<i64> = tx
        .query_row(
            "
            SELECT
              event_sequence
            FROM
              execution_event
            WHERE
              execution_id = ?
            ORDER BY
              event_sequence DESC
            LIMIT 1
          ",
            params![execution_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(internal_error_with_source)?;

    Ok(last_sequence.unwrap_or(0))
}

fn upsert_execution_event(
    tx: &Transaction<'_>,
    event: &ExecutionEvent,
    execution_id: &str,
    event_sequence: i64,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    type T = todorailway_io::ExecutionEventType;
    let (train_path_id, timeline_element_id, task_id) = match &event.event_type {
        T::SegmentStart {
            train_path_id,
            timeline_element_id,
        }
        | T::BufferStart {
            train_path_id,
            timeline_element_id,
        }
        | T::TimelineElementComplete {
            train_path_id,
            timeline_element_id,
        } => (Some(train_path_id), Some(timeline_element_id), None),
        T::TaskComplete {
            train_path_id,
            timeline_element_id,
            task_id,
        } => (
            Some(train_path_id),
            Some(timeline_element_id),
            Some(task_id),
        ),
        T::Cancel | T::Pause | T::Resume | T::Finish => (None, None, None),
    };
    tx.execute(
        "
        INSERT OR REPLACE INTO execution_event (
            event_id,
            execution_id,
            train_path_id,
            timeline_element_id,
            task_id,
            event_type,
            occurred_at_unix_ms,
            event_sequence,
            saved_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        ",
        params![
            event.event_id,
            execution_id,
            train_path_id,
            timeline_element_id,
            task_id,
            event.event_type.as_str(),
            event.occurred_at_unix_ms,
            event_sequence,
            saved_at_millis
        ],
    )
    .map_err(internal_error_with_source)?;

    Ok(())
}
fn clear_execution_events(tx: &Transaction<'_>, execution_id: &str) -> Result<(), IoError> {
    tx.execute(
        "
        DELETE FROM execution_event
        WHERE execution_id = ?
        ",
        params![execution_id],
    )
    .map_err(internal_error_with_source)?;

    Ok(())
}
fn insert_or_ignore_execution_meta(
    tx: &Transaction<'_>,
    meta: &ScheduleExecutionPersistMetaData,
    saved_at_millis: i64,
) -> Result<(), IoError> {
    tx.execute(
        "
        INSERT OR IGNORE INTO schedule_execution (
            execution_id,
            schedule_id,
            schedule_version,
            execution_status,
            started_at_unix_ms,
            finished_at_unix_ms,
            saved_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?, ?, ?)
        ",
        params![
            meta.execution_id,
            meta.schedule_id,
            meta.schedule_version as i64,
            meta.state.as_str(),
            meta.started_at_unix_ms,
            meta.finished_at_unix_ms,
            saved_at_millis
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
