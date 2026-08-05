use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{delete::check_deleted_rows, internal_io_error};

pub(super) fn delete_draft_template_schedule(
    conn: &mut Connection,
    draft_id: &str,
) -> Result<(), IoError> {
    // ON DELETE CASCADEと指定しているため、mappingテーブルの関連データは自動で削除される。Rust側でmappingテーブルの削除処理は不要
    let deleted_rows = conn
        .execute(
            "
            DELETE FROM
                draft_template_schedule
            WHERE
                draft_id = ?
            ",
            params![draft_id],
        )
        .map_err(|e| internal_io_error(e, IoOp::Delete(IoOpTarget::DraftTemplateSchedule)))?;

    check_deleted_rows(deleted_rows, IoOpTarget::DraftTemplateSchedule, draft_id)
}
