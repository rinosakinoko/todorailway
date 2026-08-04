use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{IoDraftTemplateTrainPath, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{internal_io_error, load::not_found_error};

pub(in super::super) fn load_draft_template_train_path(
    conn: &Connection,
    draft_template_train_path_id: &str,
) -> Result<IoDraftTemplateTrainPath, IoError> {
    eprintln!(
        "⚠Loading draft_template_train_path with id: {}",
        draft_template_train_path_id
    );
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
            params![draft_template_train_path_id],
            |row| {
                Ok(IoDraftTemplateTrainPath {
                    draft_id: row.get(0)?,
                    template_train_path_id: row.get(1)?,
                    name: row.get(2)?,
                    train_type: row.get(3)?,
                    timeline_elements_json: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateTrainPath)))?
        .ok_or(not_found_error(
            IoOpTarget::DraftTemplateTrainPath,
            draft_template_train_path_id,
        ))?;

    Ok(path)
}
