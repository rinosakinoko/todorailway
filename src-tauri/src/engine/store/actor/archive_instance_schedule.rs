use rusqlite::{params, Connection};
use todorailway_io::IoError;
use todorailway_types::ScheduleKey;

pub(crate) fn archive_instance_schedule(
    conn: &mut Connection,
    schedule_key: ScheduleKey,
    now: i64,
) -> Result<(), IoError> {
    let tx = conn.transaction().map_err(|e| IoError::Internal {
        details: format!("Failed to start transaction: {e}"),
    })?;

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
            params![
                now,
                schedule_key.schedule_uuid().to_string(),
                schedule_key.version_value(),
            ],
        )
        .map_err(|e| IoError::Internal {
            details: format!("Failed to archive instance schedule: {e}"),
        })?;

        tx.execute(
            "
        DELETE FROM
          schedule_snapshot
        WHERE 
          schedule_id = ? AND schedule_version = ?
            ",
            params![
                schedule_key.schedule_uuid().to_string(),
                schedule_key.version_value(),
            ],
        )
        .map_err(|e| IoError::Internal {
            details: format!("Failed to delete archived snapshot: {e}"),
        })?;
    }

    tx.commit().map_err(|e| IoError::Internal {
        details: format!("Failed to commit transaction: {e}"),
    })?;

    Ok(())
}
