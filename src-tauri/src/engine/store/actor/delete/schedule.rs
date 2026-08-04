use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{delete::check_deleted_rows, internal_io_error};

pub(super) fn delete_schedule(conn: &mut Connection, id: &str) -> Result<(), IoError> {
    let deleted_rows = conn
        .execute(
            "
        DELETE FROM 
            instance_schedule
        WHERE
            schedule_id = ?
        ",
            params![id],
        )
        .map_err(|e| internal_io_error(e, IoOp::Delete(IoOpTarget::Schedule)))?;

    check_deleted_rows(deleted_rows, IoOpTarget::Schedule, id)
}
