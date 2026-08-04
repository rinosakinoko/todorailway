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
