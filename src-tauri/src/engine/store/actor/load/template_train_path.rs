use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{IoError, IoOp, IoOpTarget, IoTemplateTrainPath};

use crate::engine::store::actor::{internal_io_error, load::not_found_error};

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
        .optional()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateTrainPath)))?
        .ok_or(not_found_error(IoOpTarget::TemplateTrainPath, id))?;

    Ok(path)
}
