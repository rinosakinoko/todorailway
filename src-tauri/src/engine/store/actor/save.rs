use rusqlite::{params, Connection, Transaction};
use todorailway_io::{IoError, IoErrorKind, IoOp, IoOpTarget, SaveOpType};

pub(super) fn save(conn: &mut Connection, op_type: SaveOpType) -> Result<(), IoError> {
    let tx = conn.transaction().map_err(internal_io_error)?;

    match op_type {
        SaveOpType::Schedule(schedule) => {
            save_schedule(&tx, schedule)?;
        }
    }

    tx.commit().map_err(internal_io_error)?;
    Ok(())
}

fn save_schedule(
    tx: &Transaction<'_>,
    schedule: todorailway_io::IoSchedule,
) -> Result<(), IoError> {
    // 学習メモ：SQL の集計は空集合で NULL を返す
    let (all_archived, max_version) = tx
        .query_row(
            "
        SELECT 
            MIN(is_archived) = 1 AS all_archived,
            MAX(schedule_version) AS max_version
        FROM 
            instance_schedule
        WHERE
            schedule_id = ?
        ",
            params![schedule.id],
            |row| {
                Ok((
                    row.get::<_, Option<bool>>(0)?,
                    row.get::<_, Option<i64>>(1)?.map(|v| v as u64),
                ))
            },
        )
        .map_err(internal_io_error)?;

    if let Some(true) = all_archived {
        return Err(IoError {
            op: IoOp::Save(IoOpTarget::Schedule),
            kind: IoErrorKind::AlreadyArchived {
                details: Some(format!(
                    "Cannot save schedule with id {} because it is already archived",
                    schedule.id
                )),
                source: None,
            },
        });
    }
    if let Some(max_version) = max_version {
        if schedule.version <= max_version {
            return Err(IoError {
                op: IoOp::Save(IoOpTarget::Schedule),
                kind: IoErrorKind::VersionInconsistency{
                    details: Some(format!(
                        "Cannot save schedule with id {} and version {} because the latest version is {}",
                        schedule.id, schedule.version, max_version
                    )),
                    source: None,
                },
            });
        }
    }

    tx.execute(
        "
        UPDATE
            instance_schedule
        SET
            is_archived = 1,
            updated_at_unix_ms = ?
        WHERE
            schedule_id = ?
        ",
        params![now_timestamp_millis(), schedule.id],
    )
    .map_err(internal_io_error)?;

    tx.execute(
        "
        INSERT INTO instance_schedule (
            schedule_id,
            schedule_version,
            schedule_name,
            note,
            is_archived,
            train_paths_json,
            tasks_json,
            start_time,
            cached_duration_ms,
            updated_at_unix_ms

        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ",
        params![
            schedule.id,
            schedule.version as i64,
            schedule.name,
            schedule.note,
            schedule.is_archived,
            schedule.train_paths_json,
            schedule.tasks_json,
            schedule.start_time,
            schedule.cached_duration_ms,
            now_timestamp_millis()
        ],
    )
    .map_err(internal_io_error)?;
    Ok(())
}

fn now_timestamp_millis() -> i64 {
    use chrono::Utc;
    Utc::now().timestamp_millis()
}

fn internal_io_error(e: impl std::error::Error + Send + Sync + 'static) -> IoError {
    IoError {
        op: IoOp::Save(IoOpTarget::Schedule),
        kind: IoErrorKind::Internal {
            source: Some(Box::new(e)),
            details: None,
        },
    }
}
