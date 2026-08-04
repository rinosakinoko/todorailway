use rusqlite::{params, Connection};
use todorailway_io::{IoDraftTemplateTrainPath, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_draft_template_train_path(
    conn: &Connection,
    id: &str,
) -> Result<IoDraftTemplateTrainPath, IoError> {
    let path = conn
        .query_row(
            "
        SELECT 
            draft_id,
            template_id,
            template_name,
            train_type,
            timeline_elements_json
        FROM 
            draft_template_train_path
        WHERE
            draft_id = ?
        ",
            params![id],
            |row| {
                Ok(IoDraftTemplateTrainPath {
                    draft_id: row.get(0)?,
                    id: row.get(1)?,
                    name: row.get(2)?,
                    train_type: row.get(3)?,
                    timeline_elements_json: row.get(4)?,
                })
            },
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateTrainPath)))?;

    Ok(path)
}
