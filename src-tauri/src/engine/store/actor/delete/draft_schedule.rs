use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{delete::check_deleted_rows, internal_io_error};

pub(super) fn delete_draft_schedule(conn: &mut Connection, draft_id: &str) -> Result<(), IoError> {
    let deleted_rows = conn
        .execute(
            "
        DELETE FROM 
            draft_instance_schedule
        WHERE
            draft_id = ?
        ",
            params![draft_id],
        )
        .map_err(|e| internal_io_error(e, IoOp::Delete(IoOpTarget::DraftSchedule)))?;

    check_deleted_rows(deleted_rows, IoOpTarget::DraftSchedule, draft_id)
}
