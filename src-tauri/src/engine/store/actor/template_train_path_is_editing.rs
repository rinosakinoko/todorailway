use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp};

use crate::engine::store::actor::internal_io_error;

pub(super) fn template_train_path_is_editing(
    conn: &Connection,
    template_train_path_id: &str,
) -> Result<bool, IoError> {
    let mut stmt = conn
        .prepare(
            "
            SELECT 
                COUNT(*) > 0
            FROM 
                draft_template_train_path
            WHERE
                template_id = ?
            ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Inspect))?;

    let is_editing: bool = stmt
        .query_row(params![template_train_path_id], |row| row.get(0))
        .map_err(|e| internal_io_error(e, IoOp::Inspect))?;

    Ok(is_editing)
}
