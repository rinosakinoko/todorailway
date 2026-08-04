use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoOp, IoOpTarget, IoTemplateTrainPath};

use crate::engine::store::actor::{internal_io_error, now_timestamp_millis};

pub(super) fn upsert_template_train_path(
    conn: &mut Connection,
    path: &IoTemplateTrainPath,
) -> Result<(), IoError> {
    conn.execute(
        "
        INSERT OR REPLACE INTO template_train_path (
            template_id,
            template_name,
            train_type,
            timeline_elements_json,,
            cached_duration_ms,
            updated_at_unix_ms,
        ) VALUES (?, ?, ?, ?, ?, ?)
   ",
        params![
            path.id,
            path.name,
            path.train_type,
            path.timeline_elements_json,
            path.cached_duration_ms,
            now_timestamp_millis(),
        ],
    )
    .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::TemplateTrainPath)))?;

    Ok(())
}
