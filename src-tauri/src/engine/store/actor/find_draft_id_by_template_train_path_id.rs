use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{IoError, IoOp};

use crate::engine::store::actor::internal_io_error;

pub(super) fn find_draft_id_by_template_train_path_id(
    conn: &Connection,
    template_train_path_id: &str,
) -> Result<Option<String>, IoError> {
    let mut stmt = conn
        .prepare(
            "
            SELECT 
                draft_id
            FROM 
                draft_template_train_path
            WHERE
                template_id = ?
            LIMIT 1
            ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Inspect))?;

    let is_editing: Option<String> = stmt
        .query_row(params![template_train_path_id], |row| row.get(0))
        .optional()
        .map_err(|e| internal_io_error(e, IoOp::Inspect))?;

    Ok(is_editing)
}
