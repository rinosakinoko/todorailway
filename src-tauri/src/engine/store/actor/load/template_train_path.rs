use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget, IoTemplateTrainPath};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_template_train_path(
    conn: &Connection,
    id: &str,
) -> Result<IoTemplateTrainPath, IoError> {
    let path = conn
        .query_row(
            "
        SELECT 
            template_id,
            template_name,
            train_type,
            timeline_elements_json,
            cached_duration_ms
        FROM 
            template_train_path
        WHERE
            template_id = ?
        ",
            params![id],
            |row| {
                Ok(IoTemplateTrainPath {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    train_type: row.get(2)?,
                    timeline_elements_json: row.get(3)?,
                    cached_duration_ms: row.get(4)?,
                })
            },
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateTrainPath)))?;

    Ok(path)
}
