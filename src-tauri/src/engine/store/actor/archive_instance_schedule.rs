use rusqlite::{params, Connection};
use todorailway_io::IoError;

pub(crate) fn archive_instance_schedule(
    conn: &mut Connection,
    schedule_id: &str,
    schedule_version: u64,
    now: i64,
) -> Result<(), IoError> {
    let tx = conn
        .transaction()
        .map_err(|e| IoError::SaveFailed(Box::new(e)))?;

    {
        tx.execute(
            "
        UPDATE 
          instance_schedule
        SET
          is_archived = 1, updated_at = ?
        WHERE
          schedule_id = ? AND schedule_version = ?
        ",
            params![now, schedule_id, schedule_version as i64],
        )
        .map_err(|e| IoError::SaveFailed(Box::new(e)))?;

        tx.execute(
            "
        DELETE FROM
          schedule_snapshot
        WHERE 
          schedule_id = ? AND schedule_version = ?
            ",
            params![schedule_id, schedule_version as i64],
        )
        .map_err(|e| IoError::SaveFailed(Box::new(e)))?;
    }

    tx.commit().map_err(|e| IoError::SaveFailed(Box::new(e)))?;

    Ok(())
}
