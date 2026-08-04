use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::internal_io_error;

pub(super) fn delete_schedule(conn: &mut Connection, id: &str) -> Result<(), IoError> {
    conn.execute(
        "
        DELETE FROM 
            instance_schedule
        WHERE
            schedule_id = ?
        ",
        params![id],
    )
    .map_err(|e| internal_io_error(e, IoOp::Delete(IoOpTarget::Schedule)))?;

    Ok(())
}
