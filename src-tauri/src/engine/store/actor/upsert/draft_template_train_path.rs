use rusqlite::{params, Connection};
use todorailway_io::{IoDraftTemplateTrainPath, IoError, IoOp, IoOpTarget};

use crate::engine::store::actor::{internal_io_error, now_timestamp_millis};

pub(super) fn upsert_draft_template_train_path(
    conn: &mut Connection,
    path: &IoDraftTemplateTrainPath,
) -> Result<(), IoError> {
    eprintln!(
        "⚠Upserting draft_template_train_path with id: {}",
        path.template_train_path_id
    );
    conn.execute(
        "
        INSERT OR REPLACE INTO draft_template_train_path (
            draft_id,
            template_id,
            template_name,
            train_type,
            timeline_elements_json,
            updated_at_unix_ms
        ) VALUES (?, ?, ?, ?, ?, ?)
   ",
        params![
            path.draft_id,
            path.template_train_path_id,
            path.name,
            path.train_type,
            path.timeline_elements_json,
            now_timestamp_millis(),
        ],
    )
    .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftTemplateTrainPath)))?;

    Ok(())
}
