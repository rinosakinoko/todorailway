use todorailway_io::{DeleteOpType, IoError, IoErrorKind, IoOp, IoOpTarget};

use crate::engine::store::actor::delete::{
    draft_schedule::delete_draft_schedule, draft_template_schedule::delete_draft_template_schedule,
    draft_template_train_path::delete_draft_template_train_path, schedule::delete_schedule,
    template_schedule::delete_template_schedule, template_train_path::delete_template_train_path,
};

mod draft_schedule;
mod draft_template_schedule;
mod draft_template_train_path;
mod schedule;
mod template_schedule;
mod template_train_path;
pub(super) fn delete(
    conn: &mut rusqlite::Connection,
    op_type: DeleteOpType,
) -> Result<(), IoError> {
    type T = DeleteOpType;
    match op_type {
        T::DraftSchedule {
            draft_schedule_id: id,
        } => delete_draft_schedule(conn, &id),
        T::DraftTemplateTrainPath {
            draft_template_train_path_id: id,
        } => delete_draft_template_train_path(conn, &id),
        T::TemplateTrainPath {
            template_train_path_id: id,
        } => delete_template_train_path(conn, &id),
        T::TemplateSchedule {
            template_schedule_id: id,
        } => delete_template_schedule(conn, &id),
        T::DraftTemplateSchedule {
            draft_template_schedule_id: id,
        } => delete_draft_template_schedule(conn, &id),
        T::Schedule { schedule_id: id } => delete_schedule(conn, &id),
    }
}

fn check_deleted_rows(
    deleted_rows: usize,
    delete_type: IoOpTarget,
    id: &str,
) -> Result<(), IoError> {
    if deleted_rows == 0 {
        Err(IoError {
            op: IoOp::Delete(delete_type),
            kind: IoErrorKind::NotFound {
                source: None,
                details: Some(format!(
                    "{} with specified ID not found(id: {})",
                    delete_type.as_str(),
                    id
                )),
            },
        })
    } else {
        Ok(())
    }
}
