use rusqlite::{params, Connection};
use todorailway_io::{DeleteOpType, IoError, IoErrorKind, IoOp};

use crate::engine::store::actor::internal_io_error;

pub(super) fn delete(
    conn: &mut rusqlite::Connection,
    op_type: DeleteOpType,
) -> Result<(), IoError> {
    type T = DeleteOpType;
    let io_op = (&op_type).into();
    match op_type {
        T::DraftSchedule {
            draft_schedule_id: id,
        } => execute_delete(
            conn,
            io_op,
            "
            DELETE FROM 
                draft_instance_schedule
            WHERE
                draft_id = ?
            ",
            &id,
        ),
        T::DraftTemplateTrainPath {
            draft_template_train_path_id: id,
        } => execute_delete(
            conn,
            io_op,
            "
            DELETE FROM 
                draft_template_train_path
            WHERE
                draft_id = ?
            ",
            &id,
        ),
        T::TemplateTrainPath {
            template_train_path_id: id,
        } => execute_delete(
            conn,
            io_op,
            "
            DELETE FROM 
                template_train_path
            WHERE
                template_id = ?
            ",
            &id,
        ),
        T::TemplateSchedule {
            template_schedule_id: id,
        } => execute_delete(
            conn,
            io_op,
            "
            DELETE FROM 
                template_schedule
            WHERE
                template_id = ?
            ",
            &id,
        ),
        T::DraftTemplateSchedule {
            draft_template_schedule_id: id,
        } => execute_delete(
            conn,
            io_op,
            "
            DELETE FROM 
                draft_template_schedule
            WHERE
                draft_id = ?
            ",
            &id,
        ),
        T::Schedule { schedule_id: id } => execute_delete(
            conn,
            io_op,
            "
            DELETE FROM 
                instance_schedule
            WHERE
                schedule_id = ?
            ",
            &id,
        ),
    }
}

fn execute_delete(
    conn: &Connection,
    op_target: IoOp,
    sql: &'static str,
    target_id: &str,
) -> Result<(), IoError> {
    let deleted_rows = conn
        .execute(sql, params![target_id])
        .map_err(|e| internal_io_error_delete_op(e, op_target))?;

    check_deleted_rows(deleted_rows, op_target, target_id)
}

fn check_deleted_rows(deleted_rows: usize, op: IoOp, id: &str) -> Result<(), IoError> {
    if deleted_rows == 0 {
        Err(IoError {
            op,
            kind: IoErrorKind::NotFound {
                source: None,
                details: Some(format!(
                    "{:?} with specified ID not found(id: {})",
                    op.target(),
                    id
                )),
            },
        })
    } else {
        Ok(())
    }
}
fn internal_io_error_delete_op(
    e: impl std::error::Error + 'static + Send + Sync,
    op: IoOp,
) -> IoError {
    internal_io_error(e, op)
}
