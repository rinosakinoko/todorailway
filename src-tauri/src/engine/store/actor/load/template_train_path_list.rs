use rusqlite::Connection;
use todorailway_io::{
    IoError, IoOp, IoOpTarget, IoTemplateTrainPathList, IoTemplateTrainPathSummary,
};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_template_train_path_list(
    conn: &Connection,
) -> Result<IoTemplateTrainPathList, IoError> {
    let mut stmt = conn
        .prepare(
            "
        SELECT 
            template_id,
            template_name,
            train_type,
            cached_duration_ms
        FROM 
            template_train_path
        ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateTrainPathList)))?;

    let summary_list = stmt
        .query_map([], |row| {
            Ok(IoTemplateTrainPathSummary {
                template_train_path_id: row.get(0)?,
                name: row.get(1)?,
                train_type: row.get(2)?,
                cashed_duration_ms: row.get(3)?,
            })
        })
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateTrainPathList)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateTrainPathList)))?;

    Ok(IoTemplateTrainPathList {
        template_train_paths: summary_list,
    })
}
