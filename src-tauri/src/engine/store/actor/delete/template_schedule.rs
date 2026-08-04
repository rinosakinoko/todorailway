use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::internal_io_error;

pub(super) fn delete_template_schedule(conn: &mut Connection, id: &str) -> Result<(), IoError> {
    // ON DELETE CASCADEと指定しているため、mappingテーブルの関連データは自動で削除される。Rust側でmappingテーブルの削除処理は不要
    conn.execute(
        "
            DELETE FROM
                template_schedule
            WHERE
                template_id = ?
            ",
        params![id],
    )
    .map_err(|e| internal_io_error(e, IoOp::Delete(IoOpTarget::TemplateSchedule)))?;

    Ok(())
}
