use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{delete::check_deleted_rows, internal_io_error};

pub(super) fn delete_draft_template_train_path(
    conn: &mut Connection,
    draft_id: &str,
) -> Result<(), IoError> {
    let deleted_rows = conn
        .execute(
            "
        DELETE FROM 
            draft_template_train_path
        WHERE
            draft_id = ?
        ",
            params![draft_id],
        )
        .map_err(|e| internal_io_error(e, IoOp::Delete(IoOpTarget::DraftTemplateTrainPath)))?;

    check_deleted_rows(deleted_rows, IoOpTarget::DraftTemplateTrainPath, draft_id)
}
