use rusqlite::{params, Connection, Transaction};
use todorailway_io::{IoError, IoErrorKind, IoOp};

pub(crate) fn archive_schedule(
    conn: &mut Connection,
    schedule_id: &str,
    schedule_version: Option<u64>,
    now: i64,
) -> Result<(), IoError> {
    let mut tx = conn.transaction().map_err(internal_io_error)?;

    match schedule_version {
        Some(version) => with_version_specified(&mut tx, schedule_id, version, now)?,
        None => without_version_specified(&mut tx, schedule_id, now)?,
    }

    tx.commit().map_err(internal_io_error)?;

    Ok(())
}

fn with_version_specified(
    tx: &mut Transaction<'_>,
    schedule_id: &str,
    schedule_version: u64,
    now: i64,
) -> Result<(), IoError> {
    tx.execute(
        "
        UPDATE 
          instance_schedule
        SET
          is_archived = 1, updated_at_unix_ms = ?
        WHERE
          schedule_id = ? AND schedule_version = ?
        ",
        params![now, schedule_id, schedule_version as i64],
    )
    .map_err(internal_io_error)?;

    tx.execute(
        "
        DELETE FROM
          schedule_snapshot
        WHERE 
          schedule_id = ? AND schedule_version = ?
            ",
        params![schedule_id, schedule_version as i64],
    )
    .map_err(internal_io_error)?;
    Ok(())
}

fn without_version_specified(
    tx: &mut Transaction<'_>,
    schedule_id: &str,
    now: i64,
) -> Result<(), IoError> {
    tx.execute(
        "
        UPDATE 
          instance_schedule
        SET
          is_archived = 1, updated_at_unix_ms = ?
        WHERE
          schedule_id = ?
        ",
        params![now, schedule_id],
    )
    .map_err(internal_io_error)?;

    tx.execute(
        "
        DELETE FROM
          schedule_snapshot
        WHERE 
          schedule_id = ?
            ",
        params![schedule_id],
    )
    .map_err(internal_io_error)?;
    Ok(())
}

fn internal_io_error(e: impl std::error::Error + Send + Sync + 'static) -> IoError {
    IoError {
        op: IoOp::Archive,
        kind: IoErrorKind::Internal {
            source: Some(Box::new(e)),
            details: None,
        },
    }
}
