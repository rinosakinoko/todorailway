use rusqlite::Connection;
use todorailway_io::{
    IoDraftTemplateTrainPathList, IoDraftTemplateTrainPathSummary, IoError, IoOp, IoOpTarget,
};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_draft_template_train_path_list(
    conn: &Connection,
) -> Result<IoDraftTemplateTrainPathList, IoError> {
    let op = IoOp::Load(IoOpTarget::DraftTemplateTrainPathList);
    let mut stmt = conn
        .prepare(
            "
        SELECT 
            draft_id,
            template_id,
            template_name,
            train_type
        FROM 
            draft_template_train_path
        ",
        )
        .map_err(|e| internal_io_error(e, op))?;

    let summary_list = stmt
        .query_map([], |row| {
            Ok(IoDraftTemplateTrainPathSummary {
                draft_template_train_path_id: row.get(0)?,
                template_train_path_id_source: row.get(1)?,
                name: row.get(2)?,
                train_type: row.get(3)?,
            })
        })
        .map_err(|e| internal_io_error(e, op))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, op))?;

    Ok(IoDraftTemplateTrainPathList {
        draft_template_train_paths: summary_list,
    })
}
